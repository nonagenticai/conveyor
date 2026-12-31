#!/usr/bin/env python3
"""The way of a work package to main. Offline: a stub `gh` and the real workflow steps (#4626).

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
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT / "scripts/ci"))
import branch_model  # noqa: E402
import pr_facts  # noqa: E402
import work_package_lineage as lineage  # noqa: E402

SB = Path(tempfile.mkdtemp(prefix="rollup-scenarios."))
REPO, HEAD_SHA, BASE_SHA = "nonagenticai/conveyor", "a" * 40, "b" * 40
FLOW = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
LIVE, MADE = "9" * 40, "2027-01-04T08:00:00Z"
A1, A2, B1 = (f"{n * 8}-2222-4333-8444-555555555555" for n in "123")
TITLES = {A1: "first", A2: "second", B1: "third"}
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


def issue(number, ids=(), labels=("unit",), state="open"):
    body = "## Parts and acceptance criteria\n\n" + "".join(
        f"```gherkin\n@verify={i}\nScenario: {i}\n  Given a\n  When b\n  Then c\n```\n"
        f"Verify: `crates/actions/tests/fixture.rs::{case_name(i)}` — {i}\n\n" for i in ids)
    # Created before the readiness gate: this file tests the way to main, not that gate.
    return {"number": number, "state": state, "created_at": "2026-12-05T09:00:00Z", "body": body, "labels": [{"name": name} for name in labels]}


def pull(number, head, base, body="", source=REPO, **over):
    return {"number": number, "state": "open", "merged": False, "merged_at": None, "merge_commit_sha": None,
            "title": "x", "created_at": "2027-01-04T09:00:00Z", "body": body, "labels": [], "changed_files": 1,
            "commits": 1, "user": {"login": "someone", "type": "User"},
            "head": {"ref": head, "sha": HEAD_SHA, "repo": {"full_name": source}},
            "base": {"ref": base, "sha": BASE_SHA}, **over}


def merged(number, head, base, body, sha):
    return pull(number, head, base, body, state="closed", merged=True, merged_at="2027-01-03T09:00:00Z",
                merge_commit_sha=sha)


# Tranche 0: ALPHA with two packages, BETA with one; each accepted on its own merged PR.
PROOF = {A1: (11, "1" * 40, ["FIX.1", "FIX.2"], 21), A2: (12, "2" * 40, ["FIX.3"], 22), B1: (13, "3" * 40, ["FIX.4"], 23)}
KEY = {A1: "ALPHA", A2: "ALPHA", B1: "BETA"}


def wp_branch(wp):
    return f"wp/{KEY[wp]}-{wp[:8]}-{TITLES[wp]}"


def package(wp, status="accepted"):
    number, sha, ids, _issue = PROOF[wp]
    evidence = {"schema": "work_package_acceptance/v1", "work_package_id": wp, "status": "accepted", "evidence": {
        "pr_number": number, "merge_sha": sha, "scenarios": {i: {"result": "pass", "sha": sha} for i in ids}}}
    return {"id": wp, "kind": "work_package", "title": TITLES[wp], "project_id": f"id-{KEY[wp]}", "status": status,
            "evidence": evidence if status == "accepted" else None}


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
    known = {}
    for wp, (number, sha, ids, closes) in PROOF.items():
        known[f"repos/{REPO}/pulls/{number}"] = merged(
            number, wp_branch(wp), f"project/{KEY[wp]}", f"Closes #{closes}\nwork package {wp}", sha)
        known[f"graphql/{number}"] = links()
        known[f"repos/{REPO}/issues/{closes}"] = issue(closes, ids, state="closed")
    return known


def show(known, row, files=("scripts/ci/x.py",), message="x", closes=()):
    """Add the open pull request under test."""
    number = row["number"]
    row["changed_files"] = len(files)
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
    rows = "\n".join(f"| `@verify={i}` | `crates/actions/tests/fixture.rs::{case_name(i)}` | pass | {HEAD_SHA[:7]} |" for i in ids)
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


def contract(row, issues, others=(), files=("scripts/ci/x.py",), known=None, rec=None):
    """Run `pr_contract.py` as the `pr-contract` job does."""
    known = dict(known or {})
    known[f"repos/{REPO}/pulls?state=open&per_page=100"] = []
    known[f"repos/{REPO}/pulls?state=closed&base={row['base']['ref']}&per_page=100"] = list(others)
    facts = {"schema": pr_facts.SCHEMA, "repo": REPO, "pull_request": row, "changed_files": list(files),
             "closing_issues": issues, "commits": [{"sha": HEAD_SHA, "commit": {"message": "x"}}],
             "closing_elsewhere": [], "author_permission": None}
    (SB / "facts.json").write_text(json.dumps(facts), encoding="utf-8")
    (SB / "rec.json").write_text(json.dumps(rec or record(A2="open")), encoding="utf-8")
    (SB / "gh.json").write_text(json.dumps(known), encoding="utf-8")
    done = subprocess.run([sys.executable, "scripts/ci/pr_contract.py", "--facts", SB / "facts.json", "--tree", ROOT,
                           "--record", SB / "rec.json", "--sequencing-table", SB / "rec.json"], capture_output=True,
                          text=True, env={**os.environ, "PATH": f"{BIN}:{os.environ['PATH']}"})
    return done.returncode, done.stdout + done.stderr


ALL = {f"FIX.{n}": "pass" for n in range(1, 5)}
ALPHA = ("project/ALPHA", "tranche/0-start", "Rolls-up: project ALPHA")
TRANCHE = ("tranche/0-start", "main", "Rolls-up: tranche 0")


def rollup(head, base, marker, rec=None, results=None, change=None):
    known = show(world(), pull(50, head, base, marker))
    if change:
        change(known)
    return attest(known, 50, rec or record(), ALL if results is None else results)


def unit(body, issues, results=None, closes=(), head=wp_branch(A2), base="project/ALPHA", message="x"):
    known = world()
    for row in issues:
        known[f"repos/{REPO}/issues/{row['number']}"] = row
    return attest(show(known, pull(50, head, base, body), closes=closes, message=message), 50,
                  record(A2="open"), {"FIX.7": "pass"} if results is None else results)


def scenario_1():
    one = "Closes #31" + dod("FIX.7")
    code, out = unit(one, [issue(31, ["FIX.7"])])
    check("a package PR is judged on the issue its body closes", code == 0 and "FIX.7" in out, out)
    code, out = unit(one, [issue(31, ["FIX.7"])], {"FIX.7": "fail"})
    check("and is refused when that scenario fails", code == 1 and "FIX.7" in out, out)
    code, out = unit(one, [issue(31, ["FIX.7"]), issue(32, ["FIX.8"])], message="Closes #32")
    check("an issue closed by a commit message counts as well", code == 1 and "FIX.8" in out, out)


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
    code, out = rollup(*ALPHA)
    check("a project roll-up judges the packages of its project", code == 0 and "2 package(s)" in out and "3 judged" in out, out)
    code, out = rollup(*TRANCHE)
    check("a tranche roll-up judges the packages of every project", code == 0 and "3 package(s)" in out and "4 judged" in out, out)


def scenario_5():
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
    plan, attested = SB / "plan.json", SB / "attested.json"
    plan.write_text(json.dumps({"required": {"p": ["FIX.1"]}}), encoding="utf-8")
    for said, rows, want in (("passed", [{"id": "FIX.1", "passed": True}], 0),
                             ("was postponed", [{"id": "FIX.1", "passed": True, "deferred": True}], 1),
                             ("is absent", [{"id": "FIX.2", "passed": True}], 1), ("has no result", [], 1)):
        attested.write_text(json.dumps({"scenarios": rows}), encoding="utf-8")
        done = subprocess.run([sys.executable, "scripts/ci/rollup_scenarios.py", "prove", "--plan", plan,
                               "--attested", attested], capture_output=True, text=True)
        check(f"a recorded scenario that {said}: exit {want}", done.returncode == want, done.stdout + done.stderr)


def scenario_7():
    for head, base, marker, want in (
        ("project/ALPHA", "main", "Rolls-up: project ALPHA", "wrong_base"),
        ("tranche/0-start", "project/ALPHA", "Rolls-up: tranche 0", "wrong_base"),
        ("project/ALPHA", "tranche/0-start", "nothing", "rollup_marker_missing"),
        ("project/ALPHA", "tranche/0-start", "<!-- Rolls-up: project ALPHA -->", "rollup_marker_missing"),
        ("project/GAMMA", "tranche/0-start", "Rolls-up: project GAMMA", "unknown_project"),
    ):
        code, out = rollup(head, base, marker)
        check(f"{head} to {base} with {marker!r}: {want}", code == 1 and want in out, out)
    code, out = unit("Closes #31" + dod("FIX.7"), [issue(31, ["FIX.7"])], base="tranche/0-start")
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
    for head, base in ((wp_branch(A1), "project/ALPHA"), ("project/ALPHA", "tranche/0-start"), ("tranche/0-start", "main")):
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


def scenario_9():
    first = flat(pull(11, wp_branch(A1), "project/ALPHA", f"work package {A1}"))
    second = flat(pull(12, wp_branch(A2), "project/ALPHA", f"work package {A2}"))
    verdict = branch_model.target_verdict(wp_branch(A1), "project/ALPHA", record())
    check("the first package PR of a project may open", verdict["ready"] and not multiplicity(first, [], A1), verdict)
    check("a second open PR of the project waits for the first",
          multiplicity(second, [first], A2) == ["duplicate_work_package_pr"], multiplicity(second, [first], A2))
    landed = {**first, "state": "closed", "merged_at": "2027-01-03T09:00:00Z"}
    check("after that merge the next package has its own PR", multiplicity(second, [landed], A2) == [], multiplicity(second, [landed], A2))
    accepted = package(A1)["evidence"]
    accepted = {**accepted, **accepted["evidence"]}
    gaps = [gap.code for gap in lineage.acceptance_gaps(record(A1="open"), accepted, [
        {**landed, "merge_commit_sha": "1" * 40, "body": f"work package {A1}\n" + issue(21, ["FIX.1", "FIX.2"])["body"]}])]
    check("the package is accepted on its PR and that merge commit", gaps == [], gaps)
    code, out = rollup(*ALPHA, rec=record(A2="open"))
    check("the project waits for its last package", code == 1 and "project_incomplete" in out and A2 in out, out)
    code, out = rollup(*ALPHA, rec=record(B1="open"))
    check("a finished project enters the tranche while another project is open", code == 0, out)
    code, out = rollup(*TRANCHE, rec=record(B1="open"))
    check("the tranche waits for that project", code == 1 and "tranche_incomplete" in out, out)
    code, out = rollup(*TRANCHE)
    check("the finished tranche enters main", code == 0, out)


OLD_RULE = re.compile(
    r"project\s*(=|is)\s*one\s+PR|project's\s+one\s+PR|one\s+PR\s+per\s+project\b(?!\s+at)|work[ -]packages?\b[^.;(>\"]{0,160}never\s+(gets?\s+)?(its|their)\s+own\s+PR|"
    r"no\s+PR\s+of\s+its\s+own|merges?\s+locally\s+into|commits-into-project|"
    r"each\s+unit\s+as\s+commits\s+on\s+its\s+`?project/", re.I)
NAMES_IT = ("test_rollup_scenarios.py", "test_owner_decisions_2026_12_29.py",
            "owner-decisions-2026-12-29.md")  # the last two are the decision of 29 December
HISTORY = ("archive/", "docs/evidence/", "docs/design/", "docs/research/")


def scenario_10():
    listed = subprocess.run(["git", "ls-files", "*.md", ".claude", ".github", "scripts/ci"],
                            capture_output=True, text=True, check=True).stdout.split("\n")
    left = []
    for name in listed:
        # CLAUDE.md is the owner's to change, and the listed files name the old rule on purpose.
        if not name or name == "CLAUDE.md" or name.startswith(HISTORY) or name.endswith(NAMES_IT):
            continue
        text = Path(name).read_text(encoding="utf-8", errors="replace")
        for hit in OLD_RULE.finditer(text):
            if not re.search(r"replaced|replaces", text[max(0, hit.start() - 300):hit.end() + 300], re.I):
                left.append(f"{name}:{text.count(chr(10), 0, hit.start()) + 1}: {' '.join(hit.group(0).split())}")
    check("no text states the rule that was replaced", not left, "\n".join(left))
    adr = Path("docs/decisions/0044-hierarchical-branch-merge-ci.md").read_text(encoding="utf-8")
    check("ADR 0044 states the rule that holds", "Every work package has its own PR" in adr)


def scenario_11():
    rec = record()
    rec["wbs_nodes"] = rec["wbs_nodes"][:2]
    rec["project_baselines"][0]["snapshot"]["wbs"] = [{"id": "gone"}]
    code, out = rollup(*ALPHA, rec=rec)
    check("packages outside the scope baseline are counted and named so",
          code == 1 and "2 work package(s)" in out and "approved scope baseline" in out, out)
    code, out = rollup(*ALPHA, rec=record(A2="cancelled"))
    check("a cancelled package still blocks, and the way out is named",
          code == 1 and "cancelled, not accepted" in out and "change request" in out, out)


def scenario_12():
    done = flat(merged(12, wp_branch(A2), "project/ALPHA", f"Closes #22\nwork package {A2}", "2" * 40))
    again = {"number": 50, "head_ref": wp_branch(A2) + "-again", "state": "open", "body": f"work package {A2}"}
    refused = ["duplicate_work_package_pr"]
    check("the same package again, without a new issue, is refused", multiplicity(again, [done], A2) == refused)
    check("closing the issue that was delivered is refused",
          multiplicity({**again, "closes": [22], "closes_open": [22]}, [done], A2) == refused)
    check("an issue that is closed already is refused",
          multiplicity({**again, "closes": [33], "closes_open": []}, [done], A2) == refused)
    check("an open issue the merged PR did not close is new work",
          multiplicity({**again, "closes": [33], "closes_open": [33]}, [done], A2) == [])
    other = {"number": 51, "head_ref": wp_branch(A1), "state": "open", "body": f"work package {A1}"}
    check("another package of the project is admitted", multiplicity(other, [done], A1) == [])
    # The contract must read the merged PRs of the project branch, or none of this is ever judged.
    row = pull(50, wp_branch(A2), "project/ALPHA", f"Closes #22\nwork package {A2}")
    code, out = contract(row, [issue(22, ["FIX.3"])], [done])
    check("pr_contract reads the merged PRs of the project branch", code == 1 and "was merged for work package" in out, out)
    code, out = contract(row, [issue(22, ["FIX.3"])])
    check("and does not say so without one", "was merged for work package" not in out, out)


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
    code, out = rollup(*ALPHA, change=lambda known: known[f"repos/{REPO}/pulls/11"].update(merged_at="2027-01-04T08:00:01Z"))
    check("a record older than the merge of a package is refused", code == 1 and "older than the merge" in out, out)
    for name, change in (("whose PR is not merged", {"merged": False}), ("merged as another commit", {"merge_commit_sha": "7" * 40})):
        code, out = rollup(*ALPHA, change=lambda known, change=change: known[f"repos/{REPO}/pulls/11"].update(change))
        check(f"a package {name} is refused", code == 1 and "PR #11 is not merged as" in out, out)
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
        way = (f"project/{key}", "tranche/0-start", f"Rolls-up: project {key}")
        code, out = rollup(*way, rec=json.loads(text))
        check(f"{key} is found by its key under its live id", code == 0 and "2 package(s)" in out, out)
        mixed = json.loads(text)
        for row in mixed["projects"]:
            row["id"] = plan if row["key"] == key else row["id"]
        code, out = rollup(*way, rec=mixed)
        check(f"{key} with its plan id beside live packages is refused, both ids named",
              code == 1 and "project_ids_disagree" in out and plan in out and live in out, out)


WHY = "Urgent-fix: the login page answers 500 for every tenant"


def ready_issue(number, tranche, extra="", labels=("unit",)):
    """An issue from after the ordering rule, with what the readiness gate wants."""
    row = issue(number, [f"FIX.{number}"], labels)
    row["created_at"] = "2027-01-02T09:00:00Z"
    row["body"] = f"{extra}\n\n## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | `{tranche}` |\n\n" + row["body"]
    return row


def scenario_15():
    """An urgent fix needs an approved work package, like any other unit."""
    def said(rec, tranche=0):
        body = f"Closes #31\n{WHY}"
        return contract(pull(50, "issue/31-x", "main", body), [ready_issue(31, tranche, WHY)], rec=rec)

    code, out = said(record())
    check("an urgent fix without a work package is refused", code == 1 and "unit_unsequenced" in out and "wp:<uuid>" in out, out)
    code, out = said(record(), 1)
    check("and one of a later tranche", code == 1 and "not the authorised active tranche" in out, out)


def scenario_16():
    """31 December 2026. Main and every branch still pin the snapshot of 27 December: no tranche is
    authorised, and project BETA does not exist yet. The real steps of the three jobs run, in order."""
    old = record(A1="open", A2="open", B1="open")
    old["tranches"][0]["state"] = "planned"
    old["projects"] = [row for row in old["projects"] if row["key"] != "BETA"]

    def way(want, name, row, now, issues=(), files=("scripts/ci/tests/fixture.sh",), others=()):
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
               "HEAD_REF": row["head"]["ref"], "BASE_REF": row["base"]["ref"], "RUNNER_TEMP": str(tree),
               "GITHUB_WORKSPACE": str(tree)}
        said = ""
        codes = []
        for text in (MODEL, CONTRACT, ROUTE):
            done = subprocess.run(["bash", "-c", text], cwd=tree, env=env, capture_output=True, text=True)
            codes.append(done.returncode)
            said += f"[{done.returncode}] {done.stdout}{done.stderr}\n"
        good = codes == [0, 0, 0] if want is None else codes[0] == 1 and codes[1] == 1 and want in said
        check(name, good, said[-2500:])

    def package_pr(wp, number):
        rows = "\n".join(f"| {name} | yes | the unit's own evidence, measured |" for name in (
            "Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable"))
        return pull(50, wp_branch(wp), f"project/{KEY[wp]}", f"""Closes #{number}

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
""")

    work = lambda wp, number: issue(number, [f"FIX.{number}"], ("unit", f"wp:{wp}"))
    way(None, "the first package PR enters its project branch", package_pr(A2, 32), record(A2="open", B1="open"), [work(A2, 32)])
    way("unknown_project", "a project the old snapshot does not know waits for the newer pin", package_pr(B1, 33), record(A2="open", B1="open"), [work(B1, 33)])
    way("project_incomplete", "a project with an open package is refused, in the published record", pull(50, *ALPHA), record(A2="open"))
    way(None, "after the last acceptance the project enters the tranche", pull(50, *ALPHA), record(B1="open"))
    way("tranche_incomplete", "the tranche waits for its last project", pull(50, *TRANCHE), record(B1="open"))
    way(None, "the finished tranche enters main, whatever main pins", pull(50, *TRANCHE), record())


def main():
    global failed
    any_failed = False
    for name in sys.argv[1:] or [f"RSCN.{n}" for n in range(1, 17)]:
        failed = False
        print(f"── {name}")
        globals()[f"scenario_{name.split('.')[1]}"]()
        print(f"{'FAIL' if failed else 'ok'}: {name}")
        any_failed = any_failed or failed
    print("rollup_scenarios: " + ("FAILED" if any_failed else "all cases passed"))
    return 1 if any_failed else 0


if __name__ == "__main__":
    sys.exit(main())
