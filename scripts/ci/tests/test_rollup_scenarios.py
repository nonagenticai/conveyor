#!/usr/bin/env python3
"""The way of a project to main. Offline: a stub `gh` and the real workflow steps (#4626).

  bash scripts/ci/tests/rollup_scenarios.sh [RSCN.N]
"""

import copy
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import textwrap
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT / "scripts/ci"))
import branch_model  # noqa: E402
import pr_facts  # noqa: E402
import rollup_scenarios  # noqa: E402
import sequencing  # noqa: E402
import work_package_claim  # noqa: E402
import work_package_lineage as lineage  # noqa: E402

SB = Path(tempfile.mkdtemp(prefix="rollup-scenarios."))
REPO, HEAD_SHA, BASE_SHA = "nonagenticai/conveyor", "a" * 40, "b" * 40
FLOW = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
LIVE, MADE = "9" * 40, "2027-01-04T08:00:00Z"
# A1 and A2 share their first 8 characters, as 335 of the 352 open packages do.
A1, A2, B1 = "11111111-2222-4333-8444-555500000a01", "11111111-9999-4333-8444-555500000a02", "33333333-2222-4333-8444-555500000b01"
TITLES = {A1: "first", A2: "second", B1: "third"}
CHECK = "crates/actions/tests/action_contract.rs"  # a test file that exists; every fixture scenario names it
failed = False


def check(name, good, detail=""):
    global failed
    print(f"{'ok' if good else 'FAIL'}: {name}" + ("" if good else f"\n    {str(detail)[-1500:]}"))
    failed = failed or not good


# A `gh` that answers from one file, and fails for any request that has no answer there.
BIN = SB / "bin"
BIN.mkdir()
(BIN / "gh").write_text(f"""#!{sys.executable}
import json, subprocess, sys
args = sys.argv[1:]
known = json.load(open({str(SB / 'gh.json')!r}))
if args[0] in ("pr", "issue"):
    key = " ".join(args[:3])
elif "graphql" in args:
    key = "graphql/" + next(a[3:] for a in args if a.startswith("pr="))
else:
    path = next(a for a in args if a.startswith("repos/"))
    key = path if path in known else path.split("?")[0]
if key not in known:
    print("gh: Not Found (HTTP 404) " + key, file=sys.stderr); sys.exit(1)
value = known[key]
if isinstance(value, dict) and "$file" in value:
    sys.stdout.buffer.write(open(value["$file"], "rb").read()); sys.exit(0)
text = value if isinstance(value, str) else json.dumps(value)
if "--jq" in args:
    done = subprocess.run(["jq", "-rc", args[args.index("--jq") + 1]], input=text, capture_output=True, text=True)
    sys.stdout.write(done.stdout); sys.stderr.write(done.stderr); sys.exit(done.returncode)
sys.stdout.write(text)
""", encoding="utf-8")
(BIN / "gh").chmod(0o755)
GH_ENV = {**os.environ, "PATH": f"{BIN}:{os.environ['PATH']}"}


def case_name(name):
    return "case_" + name.lower().replace(".", "_")


def scenarios(ids):
    return "".join(
        f"```gherkin\n@verify={i}\nScenario: {i}\n  Given a\n  When b\n  Then c\n```\n"
        f"Verify: `crates/actions/tests/action_contract.rs::{case_name(i)}` — {i}\n\n" for i in ids)


def issue(number, ids=(), labels=("unit",), state="open"):
    body = "## Parts and acceptance criteria\n\n" + scenarios(ids)
    # Created before the readiness gate: this file tests the way to main, not that gate.
    return {"number": number, "state": state, "created_at": "2026-12-05T09:00:00Z", "body": body, "labels": [{"name": name} for name in labels]}


def pull(number, head, base, body="", source=REPO, **over):
    return {"number": number, "state": "open", "merged": False, "merged_at": None, "merge_commit_sha": None,
            "title": "x", "created_at": "2027-01-04T07:00:00Z", "body": body, "labels": [], "changed_files": 1,
            "commits": 1, "user": {"login": "someone", "type": "User"},
            "head": {"ref": head, "sha": HEAD_SHA, "repo": {"full_name": source}},
            "base": {"ref": base, "sha": BASE_SHA}, **over}


def merged(number, head, base, body, sha):
    return pull(number, head, base, body, state="closed", merged=True, merged_at="2027-01-03T09:00:00Z",
                merge_commit_sha=sha)


# Tranche 0: ALPHA with two packages, both accepted on the one merged PR of the project; BETA with one,
# accepted on a package PR from before the change of 31 December.
OWN = {A1: ["FIX.1", "FIX.2"], A2: ["FIX.3"], B1: ["FIX.4"]}
PROOF = {A1: (12, "2" * 40, OWN[A1] + OWN[A2], None), A2: (12, "2" * 40, OWN[A1] + OWN[A2], None), B1: (13, "3" * 40, OWN[B1], 23)}
KEY = {A1: "ALPHA", A2: "ALPHA", B1: "BETA"}


def wp_branch(wp):
    """The older form of the name, with the first 8 characters: every package PR that may still finish has it."""
    return f"wp/{KEY[wp]}-{wp[:8]}-{TITLES[wp]}"


def programme_row(wp):
    """The one place a body names its work package by the full id: the Programme table."""
    return f"## Programme\n\n| Field | Value |\n|---|---|\n| Work package | `wp:{wp}` |\n"


def listing(own):
    """The package list of a project PR: one `###` entry per full uuid, with its scenarios."""
    return "\n\n## Parts and acceptance criteria\n\n" + "".join(
        f"### `wp:{wp}` {TITLES.get(wp, 'x')}\n\n{scenarios(ids)}" for wp, ids in own.items())


def project_body(own=None):
    return "Rolls-up: project ALPHA" + listing({A1: OWN[A1], A2: OWN[A2]} if own is None else own)


def package(wp, status="accepted"):
    number, sha, ids, _issue = PROOF[wp]
    evidence = {"schema": "work_package_acceptance/v1", "work_package_id": wp, "status": "accepted", "evidence": {
        "pr_number": number, "merge_sha": sha, "scenarios": {i: {"result": "pass", "sha": sha} for i in ids}}}
    return {"id": wp, "kind": "work_package", "title": TITLES[wp], "project_id": f"id-{KEY[wp]}", "status": status,
            "card_id": None, "evidence": evidence if status == "accepted" else None}


def record(**status):
    """The programme record; `record(A2="open")` leaves that package open."""
    names = {"A1": A1, "A2": A2, "B1": B1}
    state = {names[name]: value for name, value in status.items()}
    return {
        "tranches": [{"id": "tr0", "number": 0, "name": "Tranche 0", "state": "authorised"}],
        "projects": [{"id": f"id-{key}", "key": key, "status": "active", "meta": {"tranche": 0}} for key in ("ALPHA", "BETA")],
        "wbs_nodes": [package(wp, state.get(wp, "accepted")) for wp in (A1, A2, B1)],
        "project_baselines": [
            {"id": f"b-{key}", "project_id": f"id-{key}", "kind": "scope", "approved_by": "owner", "taken_by": "manager",
             "snapshot": {"frozen": True, "wbs": [{"id": wp} for wp in (A1, A2, B1) if KEY[wp] == key]}}
            for key in ("ALPHA", "BETA")]}


def links(*numbers):
    nodes = [{"number": n, "repository": {"nameWithOwner": REPO}} for n in numbers]
    return {"data": {"repository": {"pullRequest": {"closingIssuesReferences": {"totalCount": len(nodes), "nodes": nodes}}}}}


def world():
    """What GitHub says about the packages that are merged. It lists no closed issue below main."""
    return {
        f"repos/{REPO}/pulls/12": merged(12, "project/ALPHA", "tranche/0-tranche-0", project_body(), "2" * 40),
        f"repos/{REPO}/pulls/13": merged(13, wp_branch(B1), "project/BETA", f"Closes #23\n\n{programme_row(B1)}", "3" * 40),
        f"repos/{REPO}/issues/23": issue(23, OWN[B1], state="closed"),
        "graphql/12": links(), "graphql/13": links(),
        f"repos/{REPO}/pulls?state=closed&base=tranche/0-tranche-0&per_page=100": [],
        f"repos/{REPO}/pulls?state=closed&base=project/ALPHA&per_page=100": []}


def pushes(ref):
    return f"repos/{REPO}/activity?ref=refs/heads/{ref}&per_page=1"


def anchors_of(key):
    return f"repos/{REPO}/issues?labels=work-package,{key}&state=all&sort=created&direction=desc&per_page=1"


PACKAGE_ANCHORS = f"repos/{REPO}/issues?labels=work-package&state=all&per_page=100"


def anchors(body):
    """The anchor issue of every package a project PR lists, with the same scenarios."""
    return [{**issue(410 + n, labels=("work-package", "ALPHA", f"wp:{entry['id']}")), "body": entry["text"]}
            for n, entry in enumerate(lineage.package_list(body)[0])]


def show(known, row, files=(CHECK,), message="x", closes=()):
    """Add the open pull request under test."""
    number = row["number"]
    row["changed_files"] = len(files)
    ref = row["head"]["ref"]
    if ref.startswith("project/"):
        known.update({pushes(ref): [{"after": row["head"]["sha"], "timestamp": "2027-01-04T07:45:00Z"}],
                      PACKAGE_ANCHORS: anchors(row["body"]),
                      anchors_of(ref[8:]): [{"number": 41, "created_at": "2027-01-04T07:40:00Z"}]})
    known.update({
        f"repos/{REPO}/pulls/{number}": row, f"graphql/{number}": links(*closes),
        f"repos/{REPO}/pulls/{number}/files": [{"filename": name} for name in files],
        f"repos/{REPO}/pulls/{number}/commits": [{"sha": HEAD_SHA, "commit": {"message": message}}],
        f"pr view {number}": {"body": row["body"], "closingIssuesReferences": [
            {"url": f"https://github.com/{REPO}/issues/{n}"} for n in closes]}})
    for n in closes:
        known[f"issue view https://github.com/{REPO}/issues/{n}"] = known[f"repos/{REPO}/issues/{n}"]
    return known


def step(first_line):
    """The shell text of a workflow step, as CI runs it."""
    start = FLOW.index(f"      - {first_line}\n")
    text = FLOW[FLOW.index("        run: |\n", start) + len("        run: |\n"):]
    lines = []
    for line in text.splitlines():
        if line.strip() and not line.startswith(" " * 10):
            break
        lines.append(line)
    return textwrap.dedent("\n".join(lines)) + "\n"


ATTEST = step("name: prove every DoD row against the executed tests")
MODEL = step("name: branch-model target and roll-up check")
CONTRACT = step("name: the PR carries the issue's story, scenarios, INVEST and per-scenario evidence")
ROUTE = step("name: the PR's branch may target main")


def dod(*ids):
    """A unit's evidence table."""
    rows = "\n".join(f"| `@verify={i}` | `crates/actions/tests/action_contract.rs::{case_name(i)}` | pass | {HEAD_SHA[:7]} |" for i in ids)
    return f"\n\n## Definition of done\n\n| Scenario | Command | Result | SHA |\n|---|---|---|---|\n{rows}\n"


def published(rec):
    """The answers of GitHub about the last published record."""
    files = {"msp.json": json.dumps(rec), "programme.json": "{}"}
    rows = [{"path": name, "sha256": hashlib.sha256(text.encode()).hexdigest()} for name, text in files.items()]
    files["manifest.json"] = json.dumps({"generated_at": MADE, "files": rows})
    return {
        f"repos/{REPO}/git/ref/heads/design-pack-live": {"object": {"sha": LIVE}},
        f"repos/{REPO}/activity": [{"after": LIVE, "actor": {"login": "nonagenticai-ci-bot[bot]"}, "timestamp": MADE}],
        f"repos/{REPO}/actions/workflows/publish-pack.yml/runs": {"workflow_runs": [
            {"head_branch": "main", "conclusion": "success", "run_started_at": "2027-01-04T07:57:00Z", "updated_at": "2027-01-04T08:00:06Z"}]},
        **{f"repos/{REPO}/contents/docs/design/data/{name}": text for name, text in files.items()}}


def attest(known, number, rec, results):
    """Run the real step of `scenario-attest` for one PR; `results` is what the shards reported."""
    known = {**known, **published(rec)}
    row = known[f"repos/{REPO}/pulls/{number}"]
    work = Path(tempfile.mkdtemp(dir=SB))
    (work / "junit").mkdir()
    (work / "pinned").mkdir()
    (work / "pinned/msp.json").write_text(json.dumps(rec), encoding="utf-8")
    (work / "pinned/programme.json").write_text("{}", encoding="utf-8")
    cases = "".join(
        f'<testcase classname="conveyor-actions::fixture" name="{case_name(i)}">'
        + {"pass": "", "fail": '<failure message="no"/>', "skip": "<skipped/>"}[said] + "</testcase>"
        for i, said in results.items())
    (work / "junit/junit-1.xml").write_text(
        f'<testsuites><testsuite name="conveyor-actions::fixture">{cases}</testsuite></testsuites>', encoding="utf-8")
    (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
    env = {**os.environ, "PATH": f"{BIN}:{os.environ['PATH']}", "REPO": REPO, "PR": str(number), "HEAD_SHA": HEAD_SHA,
           "HEAD_REF": row["head"]["ref"], "BASE_REF": row["base"]["ref"], "WORK": str(work),
           "JUNIT_DIR": str(work / "junit"), "GH_TOKEN": "x"}
    done = subprocess.run(["bash", "-c", ATTEST.replace("docs/design/data", str(work / "pinned"))],
                          capture_output=True, text=True, env=env)
    return done.returncode, done.stdout + done.stderr


# `pr_contract.py` with the clock of the runner set; the script takes no flag or variable for it.
CLOCK = """import sys; sys.path.insert(0, "scripts/ci")
import datetime as dt, types, pr_facts
class Clock(dt.datetime):
    @classmethod
    def now(cls, tz=None):
        return dt.datetime.fromisoformat({0!r}).astimezone(tz)
pr_facts.dt = types.SimpleNamespace(datetime=Clock, timezone=dt.timezone)
import pr_contract; sys.exit(pr_contract.main())"""


def pack(rec):
    """A tree with this case's own design-pack snapshot: `msp.json` is git-ignored, absent in CI."""
    tree = Path(tempfile.mkdtemp(dir=SB))
    (tree / "docs/design/data").mkdir(parents=True)
    (tree / "docs/design/data/msp.json").write_text(json.dumps(rec), encoding="utf-8")
    (tree / "docs/design/data/programme.json").write_text("{}", encoding="utf-8")
    return tree


def contract(row, issues, others=(), files=("scripts/ci/x.py",), known=None, rec=None, opened=(), agreed=None, tree=ROOT, at=None,
             tranche_table=None):
    """Run `pr_contract.py` as the `pr-contract` job does."""
    known = dict(known or {})
    known[f"repos/{REPO}/pulls?state=open&per_page=100"] = list(opened)
    known[f"repos/{REPO}/pulls?state=closed&base={row['base']['ref']}&per_page=100"] = list(others)
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "pull_request": row, "changed_files": list(files),
             "closing_issues": issues, "commits": [{"sha": HEAD_SHA, "commit": {"message": "x"}}],
             "closing_elsewhere": [], "author_permission": None, "urgent_review": agreed}
    (SB / "facts.json").write_text(json.dumps(facts), encoding="utf-8")
    (SB / "rec.json").write_text(json.dumps(rec or record(A2="open")), encoding="utf-8")
    (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
    script = ["scripts/ci/pr_contract.py"] if at is None else ["-c", CLOCK.format(at)]
    extra = ["--tranche-table", str(tranche_table)] if tranche_table else []
    done = subprocess.run([sys.executable, *script, "--facts", SB / "facts.json", "--tree", tree,
                           "--record", SB / "rec.json", "--sequencing-table", SB / "rec.json", *extra], capture_output=True,
                          text=True, env={**os.environ, "PATH": f"{BIN}:{os.environ['PATH']}"})
    return done.returncode, done.stdout + done.stderr


ALL = {f"FIX.{n}": "pass" for n in range(1, 5)}
ALPHA = ("project/ALPHA", "tranche/0-tranche-0", project_body())
# No package of ALPHA is accepted before its project PR has merged.
WAITING = {"A1": "open", "A2": "open"}
BEFORE = "2026-12-31T09:18:54Z"  # #4693, the last package PR that was open when the rule changed
TRANCHE = ("tranche/0-tranche-0", "main", "Rolls-up: tranche 0")


def rollup(head, base, marker, rec=None, results=None, change=None):
    known = show(world(), pull(50, head, base, marker))
    if change:
        change(known)
    return attest(known, 50, rec or record(), ALL if results is None else results)


def unit(body, issues, results=None, closes=(), head=wp_branch(A2), base="project/ALPHA", message="x", opened=BEFORE):
    known = world()
    for row in issues:
        known[f"repos/{REPO}/issues/{row['number']}"] = row
    return attest(show(known, pull(50, head, base, body, created_at=opened), closes=closes, message=message), 50,
                  record(A2="open"), {"FIX.7": "pass"} if results is None else results)


def scenario_1():
    one = "Closes #31" + dod("FIX.7")
    code, out = unit(one, [issue(31, ["FIX.7"])])
    check("a package PR is judged on the issue its body closes", code == 0 and "FIX.7" in out, out)
    code, out = unit(one, [issue(31, ["FIX.7"])], {"FIX.7": "fail"})
    check("and is refused when that scenario fails", code == 1 and "FIX.7" in out, out)
    code, out = unit(one, [issue(31, ["FIX.7"]), issue(32, ["FIX.8"])], message="Closes #32")
    check("an issue closed by a commit message counts as well", code == 1 and "FIX.8" in out, out)
    # PR #4691 and 13 others merged below main on "not applicable": GitHub lists no closed issue there.
    three, ids = "Closes #31\nCloses #32\nCloses #33", ("FIX.6", "FIX.7", "FIX.8")
    rows = [issue(number, [name]) for number, name in zip((31, 32, 33), ids)]
    code, out = unit(three + dod(*ids), rows, dict.fromkeys(ids, "pass"))
    check("three closing lines that GitHub does not list are judged, all three",
          code == 0 and "not applicable" not in out and "attested 3/3" in out, out)
    for name in ids:
        code, out = unit(three + dod(*ids), rows, {**dict.fromkeys(ids, "pass"), name: "fail"})
        check(f"and a failed {name} refuses that PR", code == 1 and name in out, out)


def scenario_2():
    code, out = unit("no issue" + dod("FIX.7"), [])
    check("a package PR that closes nothing is refused", code == 1 and "hierarchy_pr_without_issue" in out, out)
    code, out = unit("Closes #31", [issue(31)])
    check("an issue without a scenario is refused", code == 1 and "hierarchy_pr_without_scenario" in out, out)
    code, out = unit("Closes #31", [issue(31, labels=("work-package",))])
    check("an anchor alone, without any scenario, is refused", code == 1 and "hierarchy_pr_without_scenario" in out, out)
    code, out = unit("Closes #31\nCloses #32" + dod("FIX.7"),
                     [issue(31, labels=("work-package",)), issue(32, ["FIX.7"])])
    check("an anchor beside an issue with a scenario passes", code == 0, out)
    for opened in ("2026-12-31T11:00:00Z", "2027-01-04T09:00:00Z"):
        code, out = unit("Closes #31" + dod("FIX.7"), [issue(31, ["FIX.7"])], opened=opened)
        check(f"a package PR opened at {opened} is refused: its work goes on the project branch",
              code == 1 and "package_pr_retired" in out, out)


def scenario_3():
    for head in ("automation/x-1", "dependabot/cargo/x-1", "renovate/configure", "lane/x", "fix/x"):
        code, out = unit("no issue", [], head=head, base="main")
        check(f"{head} to main without an issue: not applicable, as before", code == 0 and "not applicable" in out, out)
    ordinary = {"head": "issue/31-x", "base": "main", "closes": (31,)}
    code, out = unit("Closes #31" + dod("FIX.7"), [issue(31, ["FIX.7"])], **ordinary)
    check("an ordinary PR passes on its issue", code == 0, out)
    code, out = unit("Closes #31" + dod("FIX.7"), [issue(31, ["FIX.7"])], {"FIX.7": "fail"}, **ordinary)
    check("and is refused when its scenario fails", code == 1, out)


def scenario_4():
    code, out = rollup(*ALPHA, rec=record(**WAITING))
    check("a project PR proves the packages it lists, before any is accepted", code == 0 and "2 package(s)" in out and "3 judged" in out, out)
    code, out = rollup(*TRANCHE)
    check("a tranche roll-up judges the packages of every project", code == 0 and "3 package(s)" in out and "4 judged" in out, out)


def refused_list(name, want, body, rec=None, change=None):
    code, out = rollup(*ALPHA[:2], body, rec=rec or record(**WAITING), change=change)
    check(name, code == 1 and want in out, out)


def scenario_5():
    top, full = "Rolls-up: project ALPHA", project_body()
    refused_list("a project PR without a list is refused", "package_list_empty", top)
    refused_list("an empty list is refused", "package_list_empty", top + "\n\n## Parts and acceptance criteria\n")
    refused_list("a list inside a comment is no list", "package_list_empty", f"{top}\n<!--{listing(OWN)}-->")
    refused_list("a list inside a code block is no list", "package_list_empty",
                 f"{top}\n\n## Parts and acceptance criteria\n\n```text\n### `wp:{A1}` first\n### `wp:{A2}` second\n```\n")
    refused_list("a package that is not listed is refused, and named", f"package_missing`: work package {A2}", project_body({A1: OWN[A1]}))
    refused_list("the first 8 characters name no package", "package_id_not_full", full.replace(A2, A2[:8]))
    refused_list("a package of another project is refused", "package_unknown", project_body({**{w: OWN[w] for w in (A1, A2)}, B1: OWN[B1]}))
    refused_list("a package listed twice is refused", "package_listed_twice", full + listing({A2: ["FIX.9"]}).split("criteria\n\n")[1])
    refused_list("a listed package without a scenario is refused", "package_without_scenario", project_body({A1: OWN[A1], A2: []}))
    refused_list("a scenario without its steps is refused", "package_scenario_incomplete", full.replace("  Then c\n", "", 1))
    refused_list("a package whose only scenario is another's is refused, and named", f"package_scenario_shared`: work package {A2}",
                 project_body({A1: OWN[A1], A2: ["FIX.1"]}))
    same = project_body({A1: ["FIX.1"], A2: ["FIX.1"]})
    refused_list("two packages that share their one scenario: the first is refused", f"package_scenario_shared`: work package {A1}", same)
    refused_list("and so is the second", f"package_scenario_shared`: work package {A2}", same)
    both = ("project/ALPHA", "tranche/0-tranche-0", project_body({A1: OWN[A1], A2: [*OWN[A2], "FIX.1"]}))
    code, out = rollup(*both, rec=record(**WAITING))
    check("a shared scenario may support a package that has its own", code == 0 and "2 package(s)" in out, out)
    code, out = rollup(*both, rec=record(**WAITING), results={**ALL, "FIX.3": "fail"})
    check("but it does not stand in for that own scenario when it fails", code == 1 and "FIX.3" in out, out)
    refused_list("a scenario above the first package is refused", "scenario_without_package",
                 top + "\n\n## Parts and acceptance criteria\n\n" + scenarios(["FIX.4"]) + listing({w: OWN[w] for w in (A1, A2)}).split("criteria\n\n")[1])
    refused_list("an id in the prose that no package lists is refused", "package_scenario_unlisted", full + "\nSee `@verify=FIX.9`.\n")
    declared = record(**WAITING)
    declared["wbs_nodes"][1]["scenarios"] = ["FIX.3", "FIX.8"]
    refused_list("a scenario of the record that the list leaves out is refused", "FIX.8", full, rec=declared)

    def own_pr(known):
        known[f"repos/{REPO}/pulls?state=closed&base=project/ALPHA&per_page=100"] = [
            merged(11, wp_branch(A1), "project/ALPHA", issue(1, ["FIX.1", "FIX.5"])["body"], "1" * 40),
            pull(10, wp_branch(A1), "project/ALPHA", issue(1, ["FIX.6"])["body"], state="closed")]

    refused_list("a scenario of a package PR that merged earlier may not disappear", "FIX.5", full, change=own_pr)
    code, out = rollup(*ALPHA, rec=record(**WAITING), change=own_pr)
    check("one of a PR that was closed without a merge is not asked for", "FIX.6" not in out, out)

    def closing(known):
        known[f"repos/{REPO}/issues/31"] = issue(31, ["FIX.7"])

    refused_list("a scenario of an issue this PR closes may not be missing", "FIX.7", full + "\nCloses #31\n", change=closing)
    code, out = rollup(*TRANCHE, rec=record(B1="open"))
    check("one open package stops the tranche", code == 1 and "tranche_incomplete" in out and "BETA" in out, out)
    bare = record()
    bare["wbs_nodes"][2]["evidence"] = None
    code, out = rollup(*TRANCHE, rec=bare)
    check("an accepted package without evidence is refused", code == 1 and "rollup_package_unproven" in out and B1 in out, out)
    empty = record()
    empty["wbs_nodes"][2]["evidence"]["evidence"]["scenarios"] = {}
    code, out = rollup(*TRANCHE, rec=empty)
    check("an accepted package without scenarios is refused", code == 1 and "rollup_package_unproven" in out, out)

    def other_sha(known):
        known[f"repos/{REPO}/pulls/13"]["merge_commit_sha"] = "9" * 40

    code, out = rollup(*TRANCHE, change=other_sha)
    check("a package accepted on another commit than its merge is refused", code == 1 and "not merged as" in out, out)

    def only_anchor(known):
        known[f"repos/{REPO}/issues/23"] = issue(23, labels=("work-package",))

    code, out = rollup(*TRANCHE, change=only_anchor)
    check("a roll-up whose package shows only an anchor is refused",
          code == 1 and "rollup_package_unproven" in out and "FIX.4" in out, out)


def scenario_6():
    for said, results in (("fails", {**ALL, "FIX.4": "fail"}), ("is skipped", {**ALL, "FIX.4": "skip"}),
                          ("was not run", {k: v for k, v in ALL.items() if k != "FIX.4"})):
        code, out = rollup(*TRANCHE, results=results)
        check(f"a scenario that {said} stops the roll-up", code == 1 and "FIX.4" in out, out)
        code, out = rollup(*ALPHA, rec=record(**WAITING), results={**results, "FIX.3": results.get("FIX.4", "pass")} if "FIX.4" in results
                           else {k: v for k, v in ALL.items() if k != "FIX.3"})
        check(f"a listed scenario that {said} stops the project PR", code == 1 and "FIX.3" in out, out)
    # MQTOKEN.1-5 (#4680): a script that no CI job runs. The attestation runs it itself, or refuses.
    for name, want in (("MQFLOW.1", 0), ("MQFLOW.9", 1)):
        body = project_body({A1: OWN[A1], A2: [name]}).replace(
            f"crates/actions/tests/action_contract.rs::{case_name(name)}", f"python3 scripts/ci/tests/test_merge_flow.py {name}")
        code, out = rollup(*ALPHA[:2], body, rec=record(**WAITING), change=lambda known: known[f"repos/{REPO}/pulls/50/files"].append(
            {"filename": "scripts/ci/tests/test_merge_flow.py"}) or known[f"repos/{REPO}/pulls/50"].update(changed_files=2))
        check(f"a script that no CI job runs is run here, and {name} gives exit {want}", code == want and f"{name} [script]" in out, out)
    plan, attested = SB / "plan.json", SB / "attested.json"
    plan.write_text(json.dumps({"required": {"p": ["FIX.1"]}, "list_digest": "d"}), encoding="utf-8")
    for said, rows, want in (("passed", [{"id": "FIX.1", "passed": True}], 0),
                             ("was postponed", [{"id": "FIX.1", "passed": True, "deferred": True}], 1),
                             ("is absent", [{"id": "FIX.2", "passed": True}], 1), ("has no result", [], 1)):
        attested.write_text(json.dumps({"scenarios": rows}), encoding="utf-8")
        done = subprocess.run([sys.executable, "scripts/ci/rollup_scenarios.py", "prove", "--plan", plan,
                               "--attested", attested], capture_output=True, text=True)
        check(f"a recorded scenario that {said}: exit {want}", done.returncode == want, done.stdout + done.stderr)


def scenario_7():
    for head, base, marker, want in (
        ("project/ALPHA", "main", project_body(), "wrong_base"),
        ("tranche/0-tranche-0", "project/ALPHA", "Rolls-up: tranche 0", "wrong_base"),
        ("project/ALPHA", "tranche/0-tranche-0", project_body()[24:], "rollup_marker_missing"),
        ("project/ALPHA", "tranche/0-tranche-0", "<!-- Rolls-up: project ALPHA -->" + project_body()[24:], "rollup_marker_missing"),
        ("project/GAMMA", "tranche/0-tranche-0", "Rolls-up: project GAMMA", "unknown_project"),
    ):
        code, out = rollup(head, base, marker)
        check(f"{head} to {base} with {marker[:32]!r}: {want}", code == 1 and want in out, out)
    code, out = unit("Closes #31" + dod("FIX.7"), [issue(31, ["FIX.7"])], base="tranche/0-tranche-0")
    check("a package PR may not skip its project branch", code == 1 and "wrong_base" in out, out)


def classify(head, base, changed):
    """The part of `classify` that decides whether the tests may be skipped, as the workflow has it."""
    body = step("id: classify")
    body = body[body.index("hierarchy=false\n"):]
    end = re.search(r'if \[ "\$docs_only" = "true" \]; then\n.*?\nfi\n', body, re.S).end()
    out = SB / "out"
    out.write_text("", encoding="utf-8")
    done = subprocess.run(["bash", "-c", "set -euo pipefail\ndocs_only=false\n" + body[:end]], capture_output=True, text=True,
                          env={**os.environ, "GITHUB_OUTPUT": str(out), "PR_HEAD_REF": head, "PR_BASE_REF": base,
                               "changed": changed, "diff_range": "HEAD...HEAD", "EVENT_NAME": "pull_request", "EVENT_ACTION": "opened"})
    said = out.read_text()
    return done.returncode, "docs_only=true" in said or "generated_only=true" in said, done.stdout + done.stderr + said


def scenario_8():
    for head, base in ((wp_branch(A1), "project/ALPHA"), ("project/ALPHA", "tranche/0-tranche-0"), ("tranche/0-tranche-0", "main")):
        for changed in ("docs/x.md", "docs/evidence/x.json"):
            code, skipped, out = classify(head, base, changed)
            check(f"only {changed}, {head} to {base}: the tests run", code == 0 and not skipped, out)
    code, skipped, out = classify("issue/1-x", "main", "docs/x.md")
    check("an ordinary documentation PR is still short", code == 0 and skipped, out)


def multiplicity(row, others, wp):
    return [gap.code for gap in lineage.multiplicity_gaps({"wp_id": wp, "project_keys": ["ALPHA"]}, row, (), others,
                                                          record=record())]


def flat(row):
    return {**row, "head_ref": row["head"]["ref"]}


def receipt(known, number, attested, head_sha=HEAD_SHA, **run):
    """Run `rollup_scenarios.py receipt` for a merged PR whose CI run left the record `attested`."""
    name, box = f"unit-verification-{head_sha}", SB / "artifact.zip"
    with zipfile.ZipFile(box, "w") as archive:
        archive.writestr("unit-verification.json", json.dumps(attested))
    known = {**known, f"repos/{REPO}/actions/artifacts": {"artifacts": [
                 {"id": 7, "name": name, "expired": False, "created_at": "2027-01-03T08:00:00Z", "workflow_run": {"id": 70, "head_sha": head_sha}}]},
             f"repos/{REPO}/actions/artifacts/7/zip": {"$file": str(box)},
             f"repos/{REPO}/actions/runs/70": {"path": ".github/workflows/ci-public.yml", "event": "pull_request",
                                              "head_sha": head_sha, "status": "completed", "conclusion": "success", **run}}
    (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
    out = Path(tempfile.mkdtemp(dir=SB)) / "receipt.json"
    done = subprocess.run([sys.executable, "scripts/ci/rollup_scenarios.py", "receipt", "--repo", REPO, "--pr", str(number),
                           "--out", str(out)], capture_output=True, text=True, env=GH_ENV)
    return done.returncode, json.loads(out.read_text()) if out.exists() else None, done.stdout + done.stderr


def trees(merge="t" * 40):
    return {f"repos/{REPO}/git/commits/{'2' * 40}": {"tree": {"sha": merge}},
            f"repos/{REPO}/git/commits/{HEAD_SHA}": {"tree": {"sha": "t" * 40}}}


def digest(body):
    return rollup_scenarios.list_digest(REPO, pull(12, "project/ALPHA", "tranche/0-tranche-0", body))


def attested_rows(body=None, **change):
    rows = [{"id": f"FIX.{n}", "passed": True, "deferred": False, "detail": ""} for n in (1, 2, 3)]
    rows[2].update(change)
    return {"schema": "unit-verification/v1", "producer": "scenario-attest", "head_sha": HEAD_SHA, "scenarios": rows,
            "list_digest": digest(project_body() if body is None else body)}


def scenario_9():
    """The whole way: commits on the project branch, one PR, acceptance on its merge, the tranche, main."""
    code, out = rollup(*ALPHA, rec=record(**WAITING, B1="open"))
    check("1. the project PR passes while none of its packages is accepted", code == 0 and "2 package(s)" in out, out)
    code, out = rollup(*TRANCHE, rec=record(**WAITING, B1="open"))
    check("2. the tranche does not enter main on that", code == 1 and "tranche_incomplete" in out and A1 in out, out)
    known = {**world(), **trees()}
    code, proof, out = receipt(known, 12, attested_rows())
    check("3. after the merge the tested tree gives a receipt at the merge commit",
          code == 0 and proof["merge_sha"] == "2" * 40 and sorted(proof["scenarios"]) == ["FIX.1", "FIX.2", "FIX.3"]
          and all(row["sha"] == "2" * 40 and row["proven_at"] == HEAD_SHA for row in proof["scenarios"].values()), out)
    landed = {**flat(known[f"repos/{REPO}/pulls/12"])}
    for wp in (A1, A2):
        gaps = lineage.acceptance_gaps(record(**WAITING), {"work_package_id": wp, "status": "accepted", "evidence": proof}, [landed])
        check(f"4. {TITLES[wp]} is accepted on that one PR and merge commit", gaps == [], gaps)
    gaps = [gap.code for gap in lineage.acceptance_gaps(record(B1="open"), {"work_package_id": B1, "evidence": proof}, [landed])]
    check("   a package the PR does not list is not", gaps == ["acceptance_pr_wrong_wp"], gaps)
    code, out = rollup(*TRANCHE, rec=record(B1="open"))
    check("5. the tranche waits for the other project", code == 1 and "tranche_incomplete" in out and B1 in out, out)
    code, out = rollup(*TRANCHE)
    check("6. the finished tranche enters main", code == 0, out)
    for name, args, want in (
        ("a merge commit with another tree than the tested one", ({**world(), **trees("u" * 40)}, 12, attested_rows()), "receipt_tree_differs"),
        ("a scenario that did not pass", (known, 12, attested_rows(passed=False)), "receipt_scenario_unproven"),
        ("a postponed scenario", (known, 12, attested_rows(deferred=True)), "receipt_scenario_unproven"),
        ("a scenario the record does not name", (known, 12, {**attested_rows(), "scenarios": attested_rows()["scenarios"][:2]}), "receipt_scenario_unproven"),
        ("a list that was edited after the tests", (known, 12, attested_rows(project_body({A1: ["FIX.1"], A2: ["FIX.3"]}))), "receipt_list_changed"),
        ("a record of another commit", (known, 12, {**attested_rows(), "head_sha": "c" * 40}), "receipt_record_missing"),
    ):
        code, proof, out = receipt(*args)
        check(f"no receipt for {name}", code == 1 and proof is None and want in out, out)
    for change in ({"conclusion": "failure"}, {"path": ".github/workflows/other.yml"}, {"event": "workflow_dispatch"}, {"head_sha": "c" * 40}):
        code, proof, out = receipt(known, 12, attested_rows(), **change)
        check(f"no receipt from a run with {change}", code == 1 and proof is None and "receipt_record_missing" in out, out)
    code, proof, out = receipt({**known, f"repos/{REPO}/pulls/12": pull(12, *ALPHA)}, 12, attested_rows())
    check("no receipt before the merge", code == 1 and proof is None and "receipt_pr_not_merged" in out, out)


OLD_RULE = re.compile(
    r"(every|each|a)\s+work[ -]package\s+(has|gets|is|=)\s+(its\s+own|one|exactly\s+one)\s+(PR|pull\s+request)|"
    r"work[ -]package\s*=\s*one\s+PR|one\s+(open\s+)?PR\s+per\s+(work[ -])?package|(exactly\s+)?one\s+PR\s+per\s+work[ -]package|"
    r"project\s+has\s+one\s+open\s+PR\s+at\s+a\s+time|"
    r"accepted\s+on\s+its\s+own\s+(merged\s+)?PR", re.I)
# wp_anchor_issues.py still reads the A3 plan and changes together with that; until then its label text is old.
NAMES_IT = ("test_rollup_scenarios.py", "scripts/ci/wp_anchor_issues.py", "test_owner_decisions_2026_12_29.py",
            "owner-decisions-2026-12-29.md")  # the last two are the decision of 29 December
HISTORY = ("archive/", "docs/evidence/", "docs/design/", "docs/research/")


def scenario_10():
    listed = subprocess.run(["git", "ls-files", "*.md", ".claude", ".github", "scripts/ci"],
                            capture_output=True, text=True, check=True).stdout.split("\n")
    left = []
    for name in listed:
        # The listed files name the old rule on purpose.
        if not name or name.startswith(HISTORY) or name.endswith(NAMES_IT):
            continue
        text = Path(name).read_text(encoding="utf-8", errors="replace")
        for hit in OLD_RULE.finditer(text):
            if not re.search(r"replaced|replaces", text[max(0, hit.start() - 300):hit.end() + 300], re.I):
                left.append(f"{name}:{text.count(chr(10), 0, hit.start()) + 1}: {' '.join(hit.group(0).split())}")
    check("no text states the rule that was replaced", not left, "\n".join(left))
    adr = Path("docs/decisions/0044-hierarchical-branch-merge-ci.md").read_text(encoding="utf-8")
    check("ADR 0044 states the rule that holds", "A project has one PR" in adr and "one PR per project makes more sense to me" in adr)


def scenario_11():
    rec = record()
    rec["wbs_nodes"] = rec["wbs_nodes"][:2]
    rec["project_baselines"][0]["snapshot"]["wbs"] = [{"id": "gone"}]
    code, out = rollup(*ALPHA, rec=rec)
    check("packages outside the scope baseline are counted and named so",
          code == 1 and "2 work package(s)" in out and "approved scope baseline" in out, out)
    for way in (ALPHA, TRANCHE):
        code, out = rollup(*way, rec=record(A2="cancelled"))
        check(f"a cancelled package still blocks {way[0]}, and the way out is named",
              code == 1 and "cancelled" in out and "change request" in out, out)


def scenario_12():
    done = flat(merged(12, wp_branch(A2), "project/ALPHA", f"Closes #22\n\n{programme_row(A2)}", "2" * 40))
    again = {"number": 50, "head_ref": wp_branch(A2) + "-again", "state": "open", "body": programme_row(A2)}
    refused = ["duplicate_work_package_pr"]
    check("the same package again, without a new issue, is refused", multiplicity(again, [done], A2) == refused)
    check("closing the issue that was delivered is refused",
          multiplicity({**again, "closes": [22], "closes_open": [22]}, [done], A2) == refused)
    check("an issue that is closed already is refused",
          multiplicity({**again, "closes": [33], "closes_open": []}, [done], A2) == refused)
    check("an open issue the merged PR did not close is new work",
          multiplicity({**again, "closes": [33], "closes_open": [33]}, [done], A2) == [])
    other = {"number": 51, "head_ref": wp_branch(A1), "state": "open", "body": programme_row(A1)}
    check("another package of the project is admitted", multiplicity(other, [done], A1) == [])
    # The contract must read the merged PRs of the project branch, or none of this is ever judged.
    row = pull(50, wp_branch(A2), "project/ALPHA", f"Closes #22\n\n{programme_row(A2)}", created_at=BEFORE)
    code, out = contract(row, [issue(22, ["FIX.3"])], [done])
    check("pr_contract reads the merged PRs of the project branch", code == 1 and "was merged for work package" in out, out)
    code, out = contract(row, [issue(22, ["FIX.3"])])
    check("and does not say so without one", "was merged for work package" not in out, out)
    # The first 8 characters are shared, so they neither prove a package nor block another one.
    def named(number, wp, state="open", **over):
        return {"number": number, "head_ref": f"wp/ALPHA-{wp[:8]}-x", "state": state, "body": "", "labels": [f"wp:{wp}"], **over}

    first = named(51, A1, state="closed", merged_at="2026-12-31T08:00:00Z")
    check("a merged package does not block the one that shares its first 8 characters", multiplicity(named(50, A2), [first], A2) == [])
    check("the same package is still refused", multiplicity(named(50, A1), [first], A1) == refused)
    bare = {"number": 52, "head_ref": wp_branch(A1), "body": issue(1, ["FIX.1"])["body"], "merged_at": "x", "state": "MERGED", "merge_commit_sha": "1" * 40}
    said = {"work_package_id": A1, "evidence": {"pr_number": 52, "merge_sha": "1" * 40, "scenarios": {"FIX.1": {"result": "pass", "sha": "1" * 40}}}}
    gaps = [gap.code for gap in lineage.acceptance_gaps(record(**WAITING), said, [bare])]
    check("a branch name with 8 characters accepts nothing", gaps == ["acceptance_pr_id_missing"], gaps)
    anchors = [{"number": n, "state": "OPEN", "labels": ["work-package", "ALPHA", f"wp:{wp}"]} for n, wp in ((41, A1), (42, A2))]
    both = work_package_claim.verdict(wp_branch(A1), anchors)
    check("the first 8 characters claim nothing, and the message gives the right names",
          not both["ready"] and both["wp_id"] is None and all(f"wp/ALPHA-{wp[-8:]}-<slug>` (`wp:{wp}`)" in str(both["gaps"]) for wp in (A1, A2)), both)
    one = work_package_claim.verdict(wp_branch(A1), anchors[:1])
    check("not even when they fit a single package", not one["ready"] and one["wp_id"] is None, one)
    table = {"projects": [{"key": "ALPHA", "id": "p"}], "wbs_nodes": [{"id": wp, "kind": "work_package", "project_id": "p"} for wp in (A1, A2)]}
    for number, wp in ((41, A1), (42, A2)):
        ref = f"wp/ALPHA-{lineage.short_id(wp)}-x"
        one = work_package_claim.verdict(ref, anchors)
        check(f"the last 8 characters claim #{number}, whose first 8 are shared", one["ready"] and one["anchor"] == number and one["wp_id"] == wp, one)
        found = sequencing.wp_ids_from_branch(ref, table)
        check(f"and the record gives the package of #{number}", found == [wp], found)
        check("the older name finds nothing in the record", sequencing.wp_ids_from_branch(wp_branch(wp), table) == [])
        for name, branch in (("older", wp_branch(wp)), ("new", ref)):
            told = lineage._wp_ids_of_pr({"head_ref": branch, "body": programme_row(wp)})
            check(f"the full id in the body decides for a branch with the {name} name", told == [wp], told)
    told = lineage._wp_ids_of_pr({"head_ref": wp_branch(A1), "body": f"{A1} and {A2}"})
    check("a body with two fitting ids decides nothing for the older name", told == [], told)
    shared = json.loads((ROOT / "scripts/ci/tests/fixtures/package-short-id.json").read_text(encoding="utf-8"))["short_ids"]
    check("Rust and Python show the same 8 characters", shared and {wp: lineage.short_id(wp) for wp in shared} == shared)
    twins = [{**anchors[0]}, {**anchors[1], "labels": ["work-package", "ALPHA", f"wp:99999999-9999-4333-8444-555500000a01"]}]
    both = work_package_claim.verdict(f"wp/ALPHA-{lineage.short_id(A1)}-x", twins)
    check("last 8 characters that fit two anchors claim neither", not both["ready"] and "name the full id" in str(both["gaps"]), both)
    for number, wp in ((41, A1), (42, A2)):
        one = work_package_claim.verdict(f"wp/ALPHA-{wp}-x", anchors)
        check(f"the full id in the branch name claims #{number}", one["ready"] and one["anchor"] == number and one["wp_id"] == wp, one)
    table = {**record(**WAITING)}
    check("the record resolves a full id and no shared prefix",
          sequencing.wp_ids_from_branch(f"wp/ALPHA-{A2}-x", table) == [A2] and sequencing.wp_ids_from_branch(wp_branch(A2), table) == [])


def scenario_13():
    def read(want, name, change=None):
        known = published(record())
        if change:
            change(known)
        (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
        out = Path(tempfile.mkdtemp(dir=SB)) / "record"
        done = subprocess.run([sys.executable, "scripts/ci/live_record.py", "--repo", REPO, "--out", str(out)],
                              capture_output=True, text=True, env=GH_ENV)
        text = done.stdout + done.stderr
        code = 0 if want is None else 2 if want == "unreadable" else 1
        check(name, done.returncode == code and (want or LIVE) in text and out.is_dir() == (want is None), text)

    push, runs = f"repos/{REPO}/activity", f"repos/{REPO}/actions/workflows/publish-pack.yml/runs"
    no = "record_not_published"
    read(None, "the record the publisher pushed during its run on main is used")
    read(no, "a push by anybody else is refused", lambda known: known[push][0]["actor"].update(login="someone"))
    read(no, "a commit that is not the last push is refused", lambda known: known[push][0].update(after="8" * 40))
    read(no, "a push without any log is refused", lambda known: known.update({push: []}))
    for when, stamp in (("after", "2027-01-04T09:30:00Z"), ("before", "2027-01-04T07:56:59Z")):
        read(no, f"a push {when} the run is refused", lambda known, stamp=stamp: known[push][0].update(timestamp=stamp))
    read(no, "a run that failed is refused, also when GitHub lists it",
         lambda known: known[runs]["workflow_runs"][0].update(conclusion="failure"))
    read(no, "a run on another branch does not count", lambda known: known[runs]["workflow_runs"][0].update(head_branch="x"))
    read(no, "no successful run is refused", lambda known: known[runs].update(workflow_runs=[]))
    for name in ("msp.json", "programme.json"):
        read("record_hash_mismatch", f"another {name} than the manifest names is refused",
             lambda known, name=name: known.update({f"repos/{REPO}/contents/docs/design/data/{name}": '{"x": 1}'}))
    for gone in (push, runs, f"repos/{REPO}/contents/docs/design/data/programme.json"):
        read("unreadable", f"no answer for {gone.split('/')[-1]} is no pass", lambda known, gone=gone: known.pop(gone))
    code, out = rollup(*TRANCHE, change=lambda known: known[f"repos/{REPO}/pulls/12"].update(merged_at="2027-01-04T08:00:01Z"))
    check("a record older than the merge of a package is refused", code == 1 and "older than the merge" in out, out)
    for name, change in (("whose PR is not merged", {"merged": False}), ("merged as another commit", {"merge_commit_sha": "7" * 40})):
        code, out = rollup(*TRANCHE, change=lambda known, change=change: known[f"repos/{REPO}/pulls/12"].update(change))
        check(f"a package {name} is refused", code == 1 and "PR #12 is not merged as" in out, out)
    known = {**show(world(), pull(50, *ALPHA)), **published(record())}
    (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
    pinned = Path(tempfile.mkdtemp(dir=SB))
    (pinned / "msp.json").write_text(json.dumps(record()), encoding="utf-8")
    (pinned / "programme.json").write_text("{}", encoding="utf-8")
    for want, name in ((2, "a pinned snapshot cannot stand in for the published record"), (0, "the same record, published, can")):
        if want == 0:
            (pinned / "live-record.json").write_text(json.dumps({"commit": LIVE, "generated_at": MADE}), encoding="utf-8")
        done = subprocess.run([sys.executable, "scripts/ci/rollup_scenarios.py", "plan", "--repo", REPO, "--pr", "50",
                               "--record", str(pinned), "--out", str(pinned / "plan")], capture_output=True, text=True, env=GH_ENV)
        check(name, done.returncode == want and (pinned / "plan").exists() == (want == 0), done.stdout + done.stderr)
    for files, name in ((("docs/x.md",), "an ordinary docs-only PR"), (("docs/evidence/design-pack-snapshot-pin.json",), "a PR with only a newer pin")):
        code, out = contract(pull(50, wp_branch(A2), "project/ALPHA"), [], files=files)
        check(f"{name} is still refused", code == 1 and "docs_only_pr" in out, out)


def scenario_14():
    for key, plan, live in (
        ("REMED", "69eb632f-13e3-5e37-9197-aaf76909898d", "01a2c19e-af9e-71b5-bb15-a661ebb76b4c"),
        ("PROMPT-PARTS", "8d12c895-ded5-5b52-9701-229c02ffd0c7", "01a2c509-fa81-7844-9788-22b5113c1276"),
    ):
        text = json.dumps(record()).replace("id-ALPHA", live).replace('"ALPHA"', f'"{key}"')
        way = (f"project/{key}", "tranche/0-tranche-0", project_body().replace("ALPHA", key))
        code, out = rollup(*way, rec=json.loads(text), change=lambda known, key=key: known.update(
            {f"repos/{REPO}/pulls?state=closed&base=project/{key}&per_page=100": []}))
        check(f"{key} is found by its key under its live id", code == 0 and "2 package(s)" in out, out)
        mixed = json.loads(text)
        for row in mixed["projects"]:
            row["id"] = plan if row["key"] == key else row["id"]
        code, out = rollup(*way, rec=mixed)
        check(f"{key} with its plan id beside live packages is refused, both ids named",
              code == 1 and "project_ids_disagree" in out and plan in out and live in out, out)
    # As the live record has 2013-THE-RESEARCHER-TOOL-SCHEMAS: phases and a deliverable, no work package, beside
    # packages of a project that is gone. The message must say what is wrong, and with which project.
    bare = record()
    bare["wbs_nodes"] = [{**row, "kind": "phase"} if row["project_id"] == "id-ALPHA" else row for row in bare["wbs_nodes"]]
    bare["wbs_nodes"].append({**bare["wbs_nodes"][-1], "id": "77777777-0000-7000-8000-000000000000", "project_id": "id-GONE"})
    code, out = rollup(*ALPHA, rec=bare)
    check("a project whose record has no work package is told what the record has and what to add",
          code == 1 and "project_no_work_packages" in out and "id-ALPHA" in out and "2 phase and no work package" in out
          and "id-GONE" not in out and "Add its work packages" in out, out)


def scenario_17():
    """Ids of the plan, packages without a PR, and a record that is behind."""
    plan = json.loads(Path("docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8"))
    keys = {row["id"]: row["key"] for row in plan["projects"]}
    old = next(row for row in plan["wbs_nodes"] if row["kind"] == "work_package" and keys.get(row["project_id"]) == "S00")
    text = json.dumps(record(**WAITING)).replace('"ALPHA"', '"S00"').replace(json.dumps(TITLES[A1]), json.dumps(old["title"]))
    body = project_body().replace("ALPHA", "S00")
    no_prs = {f"repos/{REPO}/pulls?state=closed&base=project/S00&per_page=100": []}
    way = ("project/S00", "tranche/0-tranche-0")
    code, out = rollup(*way, body.replace(A1, old["id"]), rec=json.loads(text))
    check("an id of the plan is refused, and the live id is named",
          code == 1 and "package_id_replaced" in out and old["id"] in out and f"its live id is {A1}" in out, out)
    code, out = rollup(*way, body.replace(A1, old["id"]), rec=json.loads(text.replace(json.dumps(old["title"]), '"renamed"')))
    check("without a live package of that title it is refused too, and no id is guessed",
          code == 1 and "package_id_replaced" in out and "its live id is" not in out, out)

    # 17 packages of T6, T7, T11, T13 and T16 were pushed to their project branch and never had a PR.
    code, out = rollup(*way, body, rec=json.loads(text), change=lambda known: known.update(no_prs))
    check("packages that never had a PR pass on the project PR", code == 0 and "2 package(s)" in out, out)
    code, proof, out = receipt({**world(), **trees()}, 12, attested_rows())
    landed = flat(world()[f"repos/{REPO}/pulls/12"])
    for wp in (A1, A2):
        gaps = lineage.acceptance_gaps(json.loads(text), {"work_package_id": wp, "status": "accepted", "evidence": proof}, [landed])
        check(f"and {wp} is accepted on the project merge commit", code == 0 and gaps == [], gaps or out)

    empty = json.loads(text)
    empty["wbs_nodes"] = [row for row in empty["wbs_nodes"] if KEY[row["id"]] != "ALPHA"]
    empty["project_baselines"] = empty["project_baselines"][1:]
    code, out = rollup(*way, body, rec=empty)
    check("a record without the packages the plan has is out of date, not an empty project",
          code == 1 and "record_out_of_date" in out and "project_no_work_packages" not in out, out)
    empty["projects"] = empty["projects"][1:]
    code, out = rollup(*way, body, rec=empty)
    check("so is a record without the project", code == 1 and "record_out_of_date" in out, out)
    # The record is of 08:00. What counts is the last change to the project, not when the PR opened.
    late = "2027-01-04T08:00:01Z"
    code, out = rollup(*ALPHA, rec=record(**WAITING), change=lambda known: known[f"repos/{REPO}/pulls/50"].update(created_at=late))
    check("a record from before the PR passes when nothing of the project changed since", code == 0, out)
    for name, change in (
        ("commits that were pushed after the record", lambda known: known[pushes("project/ALPHA")][0].update(timestamp=late)),
        ("a package anchor that is newer than the record", lambda known: known[anchors_of("ALPHA")][0].update(created_at=late)),
        ("a push log that does not name the PR head", lambda known: known[pushes("project/ALPHA")][0].update(after="7" * 40)),
        ("an empty push log", lambda known: known.update({pushes("project/ALPHA"): []})),
    ):
        refused_list(f"a complete list is no pass with {name}", "record_out_of_date", project_body(), change=change)
    for name, key in (("push log", pushes("project/ALPHA")), ("list of anchors", anchors_of("ALPHA"))):
        code, out = rollup(*ALPHA, rec=record(**WAITING), change=lambda known: known.pop(key))
        check(f"an unreadable {name} is no pass", code != 0, out)
    code, out = rollup(*ALPHA, rec=record(**WAITING), change=lambda known: known.update({anchors_of("ALPHA"): []}))
    check("a project without anchors needs none", code == 0, out)

    # PR #4691 was green on "the PR closes no issue": GitHub lists none for a PR below main.
    code, out = rollup(*ALPHA[:2], "Rolls-up: project ALPHA\nCloses #21\nCloses #22\nCloses #23", rec=record(**WAITING),
                       change=lambda known: known.update({"graphql/50": links()}))
    check("closing lines that GitHub does not list are no way around the list",
          code == 1 and "package_list_empty" in out and "not applicable" not in out, out)
    # `pr-contract` judges these PRs too, though they close no issue.
    for name, (head, base, body), want in (
            ("a project PR without a closing line or a list", (*ALPHA[:2], "Rolls-up: project ALPHA"), "package_list_empty"),
            ("a tranche PR to main without a closing line, one package not accepted", TRANCHE, "tranche_incomplete")):
        code, out = contract(pull(50, head, base, body), [], rec=record(**WAITING))
        check(f"{name}, is refused by pr-contract", code == 1 and want in out, out)
    code, out = contract(pull(50, "automation/issue-registry-1", "main", "no issue"), [])
    check("an ordinary PR to main that closes no issue still passes there", code == 0, out)
    done = subprocess.run([sys.executable, "-I", "scripts/ci/branch_model.py", "rollup", "--record", "docs/plans/architecture/a3-remediation-plan.json",
                           "--head", "project/S00", "--base", "tranche/0-tranche-0"], capture_output=True, text=True)
    check("the plan is no record of what is accepted or in scope", done.returncode == 1 and "record_not_published" in done.stdout, done.stdout + done.stderr)


WHY = "Urgent-fix: the login page answers 500 for every tenant"


def ready_issue(number, tranche, extra="", labels=("unit",)):
    """An issue from after the ordering rule, with what the readiness gate wants."""
    row = issue(number, [f"FIX.{number}"], labels)
    row["created_at"] = "2027-01-02T09:00:00Z"
    row["body"] = f"{extra}\n\n## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | `{tranche}` |\n\n" + row["body"]
    return row


SMALL = SB / "tree"  # these cases need no search through the tests of the whole repository
SMALL.mkdir(exist_ok=True)
REVIEW = f"https://github.com/{REPO}/pull/50#issuecomment-900"
AGREED = {"url": REVIEW, "number": 50, "login": "reviewer", "state": None, "commit": None, "standing": "writer",
          "text": f"Urgent-review: agreed {HEAD_SHA}\nReviewed-by: conveyor-reviewer, session 0a1b2c3d\nChecked: the diff and the failing request"}


def urgent(number, why=WHY):
    return f"Closes #{number}\n{why}\nMade-by: conveyor-contributor, session 9f8e7d6c\nUrgent-review: {HEAD_SHA} {REVIEW}\n\n## Undo\n\nRevert the merge commit; no data changes.\n"


def scenario_15():
    """An urgent fix needs an approved work package, and waits for no project PR and no tranche."""
    later = record(A2="open")
    later["tranches"].append({"id": "tr8", "number": 8, "name": "Tranche 8", "state": "planned"})
    later["projects"][0]["meta"] = {"tranche": 8}
    later["wbs_dependencies"] = [{"from": A2, "to": B1, "kind": "needs"}]
    later["wbs_nodes"][2]["status"] = "open"
    later["dependencies"] = {"edges": [{"from": "ALPHA", "to": "BETA", "kind": "needs"}]}
    order = ("unit_unsequenced", "duplicate_work_package_pr")

    def said(rec, body=None, labels=("unit", "ALPHA", f"wp:{A2}"), head="issue/31-x", base="main", why=WHY, agreed=AGREED, **more):
        body = urgent(31) if body is None else body
        return contract(pull(50, head, base, body), [ready_issue(31, 0, why, labels)], rec=rec, agreed=agreed, tree=SMALL, **more)[1]

    out = said(record(), labels=("unit",))
    check("an urgent fix without a work package is refused", "unit_unsequenced" in out and "wp:<uuid>" in out, out)
    out = said(later, labels=("unit", f"wp:{A1[:-1]}f"))
    check("and one with a package that the record does not have", "names no WBS node" in out, out)
    unapproved = copy.deepcopy(later)
    unapproved["project_baselines"] = unapproved["project_baselines"][1:]
    check("and one whose package has no approved scope", "no accepted scope baseline" in said(unapproved))
    # Measured on #4594: its package is in tranche 8, and only tranche 0 is authorised.
    out = said(later)
    check("an urgent fix does not wait for its tranche or for the packages before it", not any(word in out for word in order), out)
    for name, change in (("without the line", {"body": urgent(31).replace(WHY, "")}), ("with the line only in the PR", {"why": ""}),
                         ("with the line only in the issue", {"body": "Closes #31"}), ("with another reason in the issue", {"why": WHY + " again"}),
                         ("without the undo", {"body": urgent(31).replace("## Undo", "## Notes")}), ("without a reviewer", {"agreed": None}),
                         ("with a review of another commit", {"body": urgent(31).replace(HEAD_SHA, "c" * 40)}),
                         ("from a package branch", {"head": wp_branch(A2), "base": "project/ALPHA"}),
                         ("from a project branch", {"head": "project/ALPHA", "base": "tranche/0-tranche-0"})):
        out = said(later, **change)
        check(f"but it does {name}", "unit_unsequenced" in out, out)

    # One PR per project: a repair and the project PR do not stop each other. The same work twice still does.
    def other(number, head, body="", base="main", labels=()):
        return pull(number, head, base, body, labels=[{"name": name} for name in labels])

    project, wp_pr = other(51, "project/ALPHA", project_body(), "tranche/0-tranche-0"), other(52, wp_branch(A2), programme_row(A2), "project/ALPHA")
    second = other(53, "issue/32-y", urgent(32), labels=("ALPHA",))
    known = {f"repos/{REPO}/issues/31": ready_issue(31, 0, WHY, ("unit", f"wp:{A2}")), f"repos/{REPO}/issues/32": ready_issue(32, 0, WHY, ("unit", "ALPHA"))}
    dup = "duplicate_work_package_pr"
    # #4833: plain issue/ lanes are exempt from duplicate_work_package_pr on shared wp labels;
    # a wp/ package PR (wp_pr) and an explicit work-package anchor still refuse.
    for name, opened, want in (("the project PR", project, False), ("a repair of another issue", second, False),
                               ("a PR of the same package", wp_pr, True), ("another repair of the same issue", other(54, "issue/31-z", urgent(31)), False)):
        out = said(later, opened=[opened], known=known)
        check(f"a repair beside {name} is {'refused' if want else 'admitted'}", (dup in out) == want, out)
    out = said(later, body="Closes #31", opened=[project], known=known)
    check("an ordinary PR beside the project PR is still refused", dup in out, out)
    anchor = issue(41, labels=("work-package", "ALPHA", f"wp:{A1}"))
    for name, opened, change, want in (
            ("a repair", second, {}, False), ("a repair that its issue does not record", second, {f"repos/{REPO}/issues/32": ready_issue(32, 0, "", ("unit", "ALPHA"))}, True),
            ("a repair whose issue cannot be read", second, {f"repos/{REPO}/issues/32": None}, True), ("an ordinary issue PR", other(53, "issue/32-y", "Closes #32", labels=("ALPHA",)), {}, True)):
        answers = {key: value for key, value in {**known, **change}.items() if value is not None}
        code, out = contract(pull(50, "project/ALPHA", "tranche/0-tranche-0", project_body() + "\nCloses #41\n"), [anchor], rec=record(**WAITING), opened=[opened], known=answers, tree=SMALL)
        check(f"the project PR beside {name} is {'refused' if want else 'admitted'}", (dup in out) == want, out)


def scenario_listed():
    """PRROUTE.8: work on the one-time list is not its project's one PR, and does not wait for it."""
    data = json.loads((ROOT / "scripts/ci/route_once.json").read_text(encoding="utf-8"))
    one, two = [row["issues"][0] for row in data["entries"] if row["ruling"] and len(row["issues"]) == 1 and row["issues"] != [4626]][:2]
    running, ended = "2027-01-04T08:00:00+01:00", data["until"]
    dup = "duplicate_work_package_pr"
    old = {**record(**WAITING), "projects": [], "wbs_nodes": [], "project_baselines": []}

    def other(number, head, body="", base="main", source=REPO, labels=("ALPHA",)):
        return pull(number, head, base, body, source=source, labels=[{"name": name} for name in labels])

    def said(name, want, number, opened, rec=None, at=running, source=REPO, head=None, body=None, base="main", wp=True):
        """The PR of issue `number` beside one open PR: is it refused as a duplicate?"""
        rec = rec or record(**WAITING)
        tree = pack(rec)
        mine = ready_issue(number, 0, "", ("unit", "ALPHA", f"wp:{A2}") if wp else ("unit",))
        known = {f"repos/{REPO}/issues/{n}": ready_issue(n, 0, "", ("unit", "ALPHA")) for n in (one, two, 32, 33) if n != number}
        known[f"repos/{REPO}/issues/{number}"] = mine
        row = pull(50, head or f"issue/{number}-x", base, body or f"Closes #{number}", source=source)
        code, out = contract(row, [mine], rec=rec, opened=[opened], known=known, tree=tree, at=at,
                             tranche_table=tree / "docs/design/data/msp.json")
        check(f"{name} is {'refused' if want else 'admitted'}", code == 1 and "unreadable" not in out and "a tagged test for" in out and (dup in out) == want, out)

    project = other(51, "project/ALPHA", project_body(), "tranche/0-tranche-0")
    listed, ordinary = other(53, f"issue/{two}-y", f"Closes #{two}"), other(53, "issue/32-y", "Closes #32")
    for pack_name, rec in (("an old pack", old), ("a newer pack", None)):
        said(f"listed work beside the project PR, {pack_name},", False, one, project, rec)
        said(f"listed work beside a package PR, {pack_name},", False, one, other(52, wp_branch(A1), programme_row(A1), "project/ALPHA"), rec)
        said(f"listed work beside an ordinary PR of the project, {pack_name},", False, one, ordinary, rec)
        said(f"listed work beside other listed work, {pack_name},", False, one, listed, rec)
        said(f"a second PR for the same listed work, {pack_name},", True, one, other(53, f"issue/{one}-y", f"Closes #{one}"), rec)
        said(f"a second PR for the same listed work without a work package, {pack_name},", True, one,
             other(53, f"issue/{one}-y", f"Closes #{one}", labels=()), rec, wp=False)
    said("an ordinary PR beside listed work", False, 33, listed)
    said("the project PR beside listed work", False, 33, listed, head="project/ALPHA", base="tranche/0-tranche-0", body=project_body() + "\nCloses #33\n")
    said("an ordinary PR beside the project PR", True, 33, project)
    said("an ordinary PR beside an ordinary one", True, 33, ordinary)
    said("listed work after the end of the list", True, one, project, at=ended)
    said("listed work from a fork", True, one, project, source="guest/conveyor")
    said("listed work that closes more", True, one, project, body=f"Closes #{one}\nCloses #33")
    said("an ordinary PR beside a fork that names listed work", True, 33, other(53, f"issue/{two}-y", f"Closes #{two}", source="guest/conveyor"))


def scenario_19():
    """A tranche closes the issues of its projects: GitHub closes them only from a PR into main."""
    done = {**merged(12, "project/ALPHA", "tranche/0-tranche-0", project_body() + "\nCloses #41\nCloses #42\n", "2" * 40)}
    old = merged(13, wp_branch(A1), "project/ALPHA", "Closes #31", "3" * 40)
    sync = merged(14, "sync/0-main", "tranche/0-tranche-0", "Closes #99", "4" * 40)
    INTO = f"repos/{REPO}/pulls?state=closed&base=tranche/0-tranche-0&per_page=100"
    known = {PACKAGE_ANCHORS: [], f"repos/{REPO}/pulls?state=closed&base=project/ALPHA&per_page=100": [old, pull(15, wp_branch(A2), "project/ALPHA", "Closes #98", state="closed")],
             **{f"repos/{REPO}/issues/{n}": issue(n, state=state) for n, state in ((31, "open"), (41, "open"), (42, "closed"))}}
    anchor, unit_issue = issue(41, labels=("work-package", "ALPHA", f"wp:{A1}")), issue(31, ["FIX.7"], ("unit", "ALPHA"))

    def said(closes, others=(done, sync), **change):
        issues = [row for row in (anchor, unit_issue, issue(77, ["FIX.9"])) if row["number"] in closes]
        body = "Rolls-up: tranche 0\n\n" + "".join(f"Closes #{n}\n" for n in closes)
        return contract(pull(50, "tranche/0-tranche-0", "main", body), issues, known={**known, INTO: list(others), **change}, rec=record(), tree=SMALL)

    code, out = said((41, 31))
    check("a tranche PR that closes the issues of its projects passes, without their evidence again", code == 0, out)
    code, out = said((41,))
    check("one that leaves an issue open is refused, with the line to add", code == 1 and "tranche_issue_left_open" in out and "Closes #31" in out and "Closes #42" not in out, out)
    code, out = said(())
    check("so is one that closes nothing, and all are named", code == 1 and "Closes #31" in out and "Closes #41" in out, out)
    check("a sync and a PR that did not merge ask for nothing", "#99" not in out and "#98" not in out, out)
    code, out = said((41, 31), **{PACKAGE_ANCHORS: anchors(project_body())})
    check("the anchor of a listed package is closed too", code == 1 and "Closes #410, Closes #411" in out, out)
    code, out = said((41, 31, 77))
    check("an issue that no project closed needs its own evidence", code == 1 and "#77" in out, out)
    code, out = contract(pull(50, *TRANCHE), [], known={INTO: [done]}, rec=record(), tree=SMALL)
    check("an unreadable list is no pass", code != 0 and "tranche_issues_unreadable" in out, out)


def scenario_16():
    """31 December 2026. Main and every branch still pin the snapshot of 27 December: no tranche is
    authorised, and project BETA does not exist yet. The real steps of the three jobs run, in order."""
    old = record(A1="open", A2="open", B1="open")
    old["tranches"][0]["state"] = "planned"
    old["projects"] = [row for row in old["projects"] if row["key"] != "BETA"]

    def way(want, name, row, now, issues=(), files=("scripts/ci/tests/fixture.sh",), others=(), stray=False):
        tree = Path(tempfile.mkdtemp(dir=SB))
        (tree / "docs/design/data").mkdir(parents=True)
        (tree / "docs/design/data/msp.json").write_text(json.dumps(old), encoding="utf-8")
        (tree / "docs/design/data/programme.json").write_text("{}", encoding="utf-8")
        shutil.copytree(ROOT / "scripts/ci", tree / "scripts/ci", ignore=shutil.ignore_patterns("tests", "__pycache__"))
        (tree / "scripts/ci/tests").mkdir()
        (tree / files[0]).write_text("".join(f"# @verify=FIX.{entry['number']}\n" for entry in issues), encoding="utf-8")
        known = {**show(world(), row, files=files), **published(now)}
        known.update({f"repos/{REPO}/issues/{entry['number']}": entry for entry in issues})
        known[f"repos/{REPO}/pulls?state=open&per_page=100"] = []
        known[f"repos/{REPO}/pulls?state=closed&base={row['base']['ref']}&per_page=100"] = list(others)
        tip = HEAD_SHA
        if row["head"]["ref"].startswith("tranche/"):
            # The step reads the commits of the tranche: here the one of project ALPHA, and perhaps one more.
            def git(*args):
                return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.hooksPath=/dev/null", *args],
                                      cwd=tree, check=True, capture_output=True, text=True).stdout.strip()
            git("init", "-q", "-b", "main")
            git("commit", "-q", "--allow-empty", "-m", "start")
            git("remote", "add", "origin", str(tree))
            git("switch", "-q", "-c", row["head"]["ref"])
            git("commit", "-q", "--allow-empty", "-m", "project ALPHA (#12)")
            tip = git("rev-parse", "HEAD")
            known[f"repos/{REPO}/pulls?state=closed&base={row['head']['ref']}&per_page=100"] = [
                merged(12, "project/ALPHA", row["head"]["ref"], project_body(), tip)]
            known[PACKAGE_ANCHORS] = []
            if stray:
                git("commit", "-q", "--allow-empty", "-m", "pushed by hand")
                tip = git("rev-parse", "HEAD")
        (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
        (tree / "bin").mkdir()
        # The runner's clock, for every script a step starts.
        (tree / "bin/python3").write_text(f"""#!{sys.executable}
import datetime as d, runpy, sys
class Clock(d.datetime):
    @classmethod
    def now(cls, tz=None):
        return d.datetime.fromisoformat("2026-12-31T10:00:00+01:00").astimezone(tz)
real, d.datetime = d.datetime, Clock
Clock.fromisoformat = classmethod(lambda cls, text: real.fromisoformat(text))
if sys.argv[1] in ("-c", "-"):
    import os; os.execv(sys.executable, [sys.executable, *sys.argv[1:]])
sys.argv = sys.argv[1:]; sys.path.insert(0, "scripts/ci")
runpy.run_path(sys.argv[0], run_name="__main__")
""", encoding="utf-8")
        (tree / "bin/python3").chmod(0o755)
        env = {**GH_ENV, "PATH": f"{tree / 'bin'}:{GH_ENV['PATH']}", "REPO": REPO, "PR_NUMBER": str(row["number"]),
               "HEAD_REF": row["head"]["ref"], "HEAD_SHA": tip, "BASE_REF": row["base"]["ref"], "RUNNER_TEMP": str(tree),
               "GITHUB_WORKSPACE": str(tree)}
        said = ""
        codes = []
        for text in (MODEL, CONTRACT, ROUTE):
            done = subprocess.run(["bash", "-c", text], cwd=tree, env=env, capture_output=True, text=True)
            codes.append(done.returncode)
            said += f"[{done.returncode}] {done.stdout}{done.stderr}\n"
        # The other two jobs read the record and the issues; only the first one reads the commits.
        good = codes == [0, 0, 0] if want is None else codes[0] == 1 and (stray or codes[1] == 1) and want in said
        check(name, good, said[-2500:])

    def package_pr(wp, number):
        # One of the package PRs that were open when the rule changed.
        rows = "\n".join(f"| {name} | yes | the unit's own evidence, measured |" for name in (
            "Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable"))
        return pull(50, wp_branch(wp), f"project/{KEY[wp]}", f"""Closes #{number}

{programme_row(wp)}
## User story

As a maintainer, I want the package on its project branch, so that it is accepted there.

{issue(number, [f"FIX.{number}"])["body"]}
## Definition of ready

| Criterion | Pass | Evidence |
|---|---|---|
{rows}

## Definition of done

| Scenario | Command | Result | SHA |
|---|---|---|---|
| `@verify=FIX.{number}` | `bash scripts/ci/tests/fixture.sh` | pass | {HEAD_SHA[:10]} |
""", created_at=BEFORE)

    work = lambda wp, number: issue(number, [f"FIX.{number}"], ("unit", f"wp:{wp}"))
    way(None, "a package PR that was already open enters its project branch", package_pr(A2, 32), record(A2="open", B1="open"), [work(A2, 32)])
    way("unknown_project", "a project the old snapshot does not know waits for the newer pin", package_pr(B1, 33), record(A2="open", B1="open"), [work(B1, 33)])
    late = {**package_pr(A2, 32), "created_at": "2026-12-31T11:00:00Z"}
    way("package_pr_retired", "one opened after the change is refused", late, record(A2="open", B1="open"), [work(A2, 32)])
    way("package_missing", "a project PR that leaves out a package is refused", pull(50, *ALPHA[:2], project_body({A1: OWN[A1]})), record(**WAITING))
    way(None, "the project PR that lists them all enters the tranche, before any acceptance", pull(50, *ALPHA), record(**WAITING, B1="open"))
    way("tranche_incomplete", "the tranche waits for its last project", pull(50, *TRANCHE), record(B1="open"))
    way(None, "the finished tranche enters main, whatever main pins", pull(50, *TRANCHE), record())
    way("pushed by hand) is not on main", "a finished tranche with one commit pushed by hand is refused, by name", pull(50, *TRANCHE), record(), stray=True)


def scenario_18():
    """The scenarios come from the anchor issue of the package, and name a check that its work touched."""
    full = project_body()

    def anchor(change):
        def apply(known):
            change(known[PACKAGE_ANCHORS])
        return apply

    def text(old, new, at=0):
        return anchor(lambda rows: rows[at].update(body=rows[at]["body"].replace(old, new)))

    for name, want, change in (
        ("a package without an anchor issue is refused, and told where to write", f"`package_anchor_missing`: work package {A2}", anchor(lambda rows: rows.pop())),
        ("an anchor with another id is refused, with both ids, even when the first 8 characters agree", f"#411 carries `wp:{A2[:8]}-0000-7000-8000-000000000000`",
         anchor(lambda rows: rows[1].update(labels=[{"name": name} for name in ("work-package", "ALPHA", f"wp:{A2[:8]}-0000-7000-8000-000000000000")]))),
        ("an anchor without scenarios is refused, and told where to write", "`package_anchor_empty`: anchor #410", anchor(lambda rows: rows[0].update(body="## Claim"))),
        ("two anchors for one package are refused", "`package_anchor_ambiguous`", anchor(lambda rows: rows.append({**rows[0], "number": 499}))),
        ("a scenario of the anchor that the PR leaves out is refused", "FIX.8", anchor(lambda rows: rows[0].update(body=rows[0]["body"] + scenarios(["FIX.8"])))),
        ("a scenario that only the PR has is refused", "`package_scenario_unsourced`", text(scenarios(["FIX.2"]).strip(), "")),
        ("another command than the anchor has is refused", "`package_scenario_differs`", text(case_name("FIX.1"), "case_other")),
        ("another outcome than the anchor has is refused", "`package_scenario_differs`", text("Then c", "Then something stronger")),
    ):
        refused_list(name, want, full, change=change)
    code, out = rollup(*ALPHA, rec=record(**WAITING), change=lambda known: known.pop(PACKAGE_ANCHORS))
    check("unreadable anchors are no pass", code == 2, out)
    code, out = rollup(*ALPHA, rec=record(**WAITING), change=text("\n", "\r\n"))
    check("other line ends are the same scenario", code == 0, out)

    # A Rust command names its package, and a test of a grouped target is in the file of its module.
    actions = "crates/actions/tests/"
    for args, want in (
        ("-p conveyor-actions --test work_package_pr -- a_test", [actions + "work_package_pr.rs"]),
        ("-p conveyor-actions --test integration work_package_lineage_record::a_test", [actions + "work_package_lineage_record.rs"]),
        ("-p conveyor-actions --test integration -- work_package_lineage_record::a_test", [actions + "work_package_lineage_record.rs"]),
        ("-p conveyor-actions --test integration", [actions + "all.rs"]),
        ("-p conveyor-actions --test integration nowhere::a_test", []),
        ("-p conveyor-store --test work_package_pr", []),
        ("-p nowhere --test integration", []),
    ):
        got = rollup_scenarios.check_files(f"cargo test {args}")
        check(f"the file behind `{args}`", got == want, str(got))

    # Measured by the reviewer: `python3 -I scripts/ci/pr_route.py --help` passed for seven packages.
    def named(command, reason=""):
        old = f"Verify: `{CHECK}::{case_name('FIX.3')}` — FIX.3"
        assert old in full
        return full.replace(old, f"Verify: `{command}` — FIX.3{reason}")

    refused_list("a command that is no test is refused", "`package_check_unnamed`", named("python3 -I scripts/ci/pr_route.py --help"))
    refused_list("a test that does not exist is refused", "`package_check_unnamed`", named("crates/actions/tests/nowhere.rs::x"))
    refused_list("a live scenario cannot be proven before the merge", "`package_scenario_after_merge`", named("live: service_endpoint.test"))
    other = "python3 scripts/ci/tests/test_merge_flow.py MQFLOW.1"
    refused_list("a test that the project did not touch is refused", "`package_check_untouched`", named(other))
    refused_list("a reason of one word does not lift that", "`package_check_untouched`", named(other, "\n\nUnchanged-check: FIX.3 — exists"))
    refused_list("nor does the reason of another scenario", "`package_check_untouched`",
                 named(other, "\n\nUnchanged-check: FIX.9 — this test already covers the behaviour that moved"))
    code, out = rollup(*ALPHA[:2], named(other, "\n\nUnchanged-check: FIX.3 — this test already covers the behaviour that moved"), rec=record(**WAITING))
    check("a stated reason lifts it, and the reviewer sees it", "package_check_untouched" not in out and "::notice" in out
          and "FIX.3" in out and "already covers the behaviour" in out, out)


def main():
    global failed
    any_failed = False
    for name in sys.argv[1:] or [f"RSCN.{n}" for n in range(1, 20)] + ["PRROUTE.8"]:
        failed = False
        print(f"── {name}")
        globals()["scenario_listed" if name == "PRROUTE.8" else f"scenario_{name.split('.')[1]}"]()
        print(f"{'FAIL' if failed else 'ok'}: {name}")
        any_failed = any_failed or failed
    print("rollup_scenarios: " + ("FAILED" if any_failed else "all cases passed"))
    return 1 if any_failed else 0


if __name__ == "__main__":
    sys.exit(main())
