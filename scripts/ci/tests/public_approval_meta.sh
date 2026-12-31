#!/usr/bin/env bash
# conveyor#4720 — approval metadata is published by reviewed field.
#
# @verify=APPMETA.6 a closure gate with a withheld target stays refused
# @verify=APPMETA.7 a demo credit with placeholder evidence stays refused
# @verify=APPMETA.8 a stored pack that breaks the rule, or cannot be read, is refused
# @verify=APPMETA.9 every publish path runs the check before it publishes
# @verify=APPMETA.10 the served files are read back without a login
#
# Each scenario also runs with the rule broken in a copy, and must then fail: a check that stays
# green without the rule proves nothing. Every value here is made up. The projection itself is
# tested in crates/store/tests/snapshot_approval_meta.rs.
#
# Usage: bash scripts/ci/tests/public_approval_meta.sh [APPMETA.6 … APPMETA.10]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)" || exit 1
exec python3 -I - "$root" "$@" <<'PY'
import contextlib
import copy
import http.server
import importlib.util
import json
import random
import re
import shutil
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

ROOT = Path(sys.argv[1])
CHECK = "scripts/ci/check-public-approval-meta.py"
LIST = "crates/store/src/public_approval_meta.txt"
SENTENCE = "a made-up sentence nobody reviewed"
PROJECT = "11111111-1111-4111-8111-111111111111"
ROW = "22222222-2222-4222-8222-222222222222"
REQUESTER = "33333333-3333-4333-8333-333333333333"
APPROVER = "44444444-4444-4444-8444-444444444444"
CARD = "55555555-5555-4555-8555-555555555555"
STEP = "66666666-6666-4666-8666-666666666666"


def load(path, name):
    # verify-project.py and claim_truth.py import their neighbours.
    for folder in (ROOT / "scripts", ROOT / "scripts/ci"):
        if str(folder) not in sys.path:
            sys.path.insert(0, str(folder))
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


check = load(ROOT / CHECK, "public_approval_meta")
RULE = check.Rule(check.read_list(ROOT / LIST))


@contextlib.contextmanager
def mutated(name, value):
    """The check module with one of its words replaced."""
    before = getattr(check, name)
    setattr(check, name, value)
    try:
        yield
    finally:
        setattr(check, name, before)


SCENARIO = {"key": "the-list-decides", "verify": "FIXTURE.1"}


def done(evidence):
    """The published evidence of one definition-of-done row."""
    row = {"scenario": SCENARIO["key"], "verified": True, "evidence": evidence}
    return RULE.dod(row, [SCENARIO])["evidence"]


def shared_cases():
    """The cases the Rust filter answers in its own unit test: one rule, two readers."""
    cases = json.loads((ROOT / "crates/store/tests/public_approval_meta_cases.json").read_text())
    assert cases, "no shared cases"
    for case in cases:
        publish = {"meta": RULE.meta, "via": RULE.via, "demo": RULE.demo, "dod": done}[case["door"]]
        got = publish(case["in"])
        assert got == case["out"], f"{case['name']}: {got}"
        assert publish(got) == got, f"{case['name']}: a second pass changes the answer"


def closure(meta, requester=REQUESTER):
    """The verdict of the shared closure check on one published closure gate."""
    truth = sys.modules.get("claim_truth") or load(
        ROOT / "scripts/ci/claim_truth.py", "claim_truth"
    )
    gate = {
        "id": ROW, "project_id": PROJECT, "gate": "closure", "status": "approved",
        "requested_by": requester, "created_at": "2026-01-01T00:00:00Z", "meta": meta,
    }
    decision = {"approval_id": ROW, "decision": "approve", "approver_id": APPROVER}
    return truth.closure_gate_result(PROJECT, [gate], [decision]).ok


def done_row(evidence, verified):
    """What the three readers of a definition-of-done row make of it: a card that proves its
    scenario by a recorded run, or by a step of that run, and by nothing else."""
    nine = sys.modules.get("nine_gate") or load(
        ROOT / "scripts/ci/nine_gate_evaluator.py", "nine_gate"
    )
    progress = sys.modules.get("progress") or load(
        ROOT / "scripts/build-programme-progress.py", "progress"
    )
    standards = sys.modules.get("standards") or load(
        ROOT / "scripts/generate-standards.py", "standards"
    )
    dod = [{"scenario": SCENARIO["key"], "verified": verified, "evidence": evidence}]
    spec = {"version": 1, "scenarios": [SCENARIO], "dod": dod}
    card = {"id": CARD, "board_id": "b", "spec": spec}
    ran = {"status": "succeeded", "scenario_keys": [SCENARIO["key"]]}
    work = {
        "cards": [card],
        "boards": [{"id": "b", "project_id": PROJECT}],
        "runs": [{"id": ROW, "card_id": CARD, "work_package_spec_version": 1, **ran}],
        "run_steps": [{"id": STEP, "run_id": ROW, "action": "example.run", **ran}],
    }
    node = {
        "id": "n", "project_id": PROJECT, "card_id": CARD, "kind": "work_package",
        "status": "accepted",
    }
    failures, unknowns = nine._verification_problems(node, work, frozenset({"example.run"}))
    # Without its runs, so the definition-of-done row alone decides.
    completion = progress.compute_completion(
        [{"id": PROJECT, "key": "EXAMPLE"}], {"wbs_nodes": [node]}, {**work, "runs": []}, [], {}, ""
    )
    record = standards.work_package_spec_rows({"spec": spec}, {"part": "dod"})
    return {
        "nine": 0 if failures else 1 if unknowns else 2,
        "progress": completion,
        "record": [(row["verified"], bool(row["evidence"])) for row in record],
    }


def never_milder():
    """Each reader of the public rows gives the same verdict after the rule, or a stricter one."""
    good = {"scenario": SCENARIO["key"], "run_id": ROW}
    step = {"scenario_id": SCENARIO["verify"], "run_id": ROW, "step_id": STEP}
    braced = "{" + APPROVER + "}"
    wrong = [
        SENTENCE, None, {}, {"note": SENTENCE}, {"scenario": SCENARIO["key"], "run_id": APPROVER},
        {**good, "scenario": "another"}, {**good, "scenario": "another", "scenario_id": "FIXTURE.1"},
        {**good, "scenario": "", "scenario_id": "FIXTURE.1"}, {**good, "proof_id": APPROVER},
        {**good, "proof_id": braced}, {**good, "step_id": braced}, {"scenario": SCENARIO["key"]},
    ]
    rows = [[], [good], [step], [{**good, "note": SENTENCE}], [{**good, "step_id": ""}], SENTENCE]
    rows += [[item] for item in wrong] + [[good, item] for item in wrong]
    rows += [[item, step] for item in wrong] + [[SENTENCE, item] for item in wrong]
    passed = 0
    for evidence in rows:
        for verified in (True, False):
            before, after = done_row(evidence, verified), done_row(done(evidence), verified)
            assert after == before, f"a reader changes its verdict: {evidence}: {before} {after}"
            passed += before["nine"] == 2
            if isinstance(evidence, list):
                assert len(done(evidence)) == len(evidence), f"an item is gone: {evidence}"
    assert passed > 20, "rows with a real run pass"
    # The closure check over every pair of a target and a requester.
    targets = [None, "", 0, [], {}, 5, SENTENCE, PROJECT, f"project/{PROJECT}/close",
               f"project/{ROW}/close", f"project/{PROJECT}/close "]
    requesters = [None, "", SENTENCE, APPROVER, REQUESTER, 5, [APPROVER]]
    metas = [{"target": t, "taken_by": r} for t in targets for r in requesters]
    for meta in metas:
        for requester in (None, REQUESTER, APPROVER):
            if not closure(meta, requester):
                assert not closure(RULE.meta(meta), requester), f"a refused gate passes: {meta}"


def appmeta_6():
    shared_cases()
    never_milder()
    right = {"target": f"project/{PROJECT}/close"}
    assert closure(RULE.meta(right)), "the project's own target closes it"
    wrong = [f"project/{ROW}/close", SENTENCE, "host/example/unit/example/restart", 7, {"note": SENTENCE}]
    for target in wrong:
        assert not closure({"target": target}), f"the stored gate is refused: {target}"
        assert not closure(RULE.meta({"target": target})), f"the published gate is refused: {target}"
    assert RULE.meta({"target": SENTENCE}) == {"target": "withheld"}
    # Without the mark the target would be absent, and the closure check passes an absent target.
    with mutated("WITHHELD", None):
        assert closure(RULE.meta({"target": SENTENCE})), "the mark is what keeps the gate refused"
    # The mark has none of the reviewed forms, so no reader can take it for a value.
    for form, listed in RULE.reviewed.items():
        if form[0] in ("meta", "via") and listed[0] != "evidence":
            assert RULE.field(form[0], form[1], "withheld") is check.MISSING, form
    assert not check.is_reference("withheld") and not check.is_reference("placeholder")


def typed():
    """The reader in t10_live_governance.sh that refuses an untyped evidence item."""
    text = (ROOT / "scripts/ci/tests/t10_live_governance.sh").read_text()
    source = re.search(r"^def typed_evidence\(.*?(?=^\S)", text.split("PY'\n", 1)[-1], re.M | re.S)
    assert source, "the typed-evidence reader is found"

    class Refused(Exception):
        pass

    def require(condition, message):
        if not condition:
            raise Refused(message)

    space = {"require": require, "CheckFailure": Refused}
    exec(source[0], space)

    def accepts(evidence):
        try:
            return space["typed_evidence"](evidence)
        except Refused:
            return False

    return accepts


def demo(evidence):
    """The verdict of the demo-credit check on one published credit."""
    verify = sys.modules.get("verify_project") or load(
        ROOT / "scripts/verify-project.py", "verify_project"
    )

    class Record:
        msp = {"demo_credits": [{"deliverable_id": ROW, "evidence": evidence}]}

        def project(self, _key):
            return {"id": PROJECT}

    nodes = [{"id": ROW, "kind": "deliverable", "status": "accepted"}]
    verify._wbs_nodes = lambda _snapshot, _row: nodes
    return verify.check_demo_credits(Record(), "EXAMPLE", {})[0]


def appmeta_7():
    good = [{"ref": "docs/example/file.md", "note": SENTENCE}]
    assert demo(good) and demo(RULE.demo(good)), "a credit with a reference stays accepted"
    placeholders = [
        [{"ref": ROW}, {"ref": "TBD"}],
        [{"ref": ROW, "note": "not measured yet"}],
        [{"ref": ROW, "note": {"result": ["n/a"]}}],
        [{"ref": ROW, "path": None}],
        [ROW, "unknown"],
        "placeholder",
    ]
    for evidence in placeholders:
        assert not demo(evidence), f"the stored credit is refused: {evidence}"
        assert not demo(RULE.demo(evidence)), f"the published credit is refused: {evidence}"
    assert not demo(RULE.demo([{"note": SENTENCE}])), "a credit without a reference is no evidence"
    # The same for evidence of any shape: what the check refuses, it refuses after the rule too.
    dice = random.Random(4720)
    leaves = [ROW, "docs/example/file.md", "#12", SENTENCE, "tbd", "N/A", "none", "", None, 5, True]
    names = ["ref", "id", "kind", "path", "evidence", "note", "unknown", "none"]

    def grow(depth):
        kind = dice.random()
        if depth == 0 or kind < 0.45:
            return dice.choice(leaves)
        if kind < 0.7:
            return [grow(depth - 1) for _ in range(dice.randint(0, 3))]
        return {dice.choice(names): grow(depth - 1) for _ in range(dice.randint(0, 3))}

    shapes = [grow(4) for _ in range(20000)]
    shapes += [[ROW, item] for item in (None, "", " ", {}, 5, {"id": None}, {"note": 5}, SENTENCE)]
    for reader in (demo, typed()):
        refused = [evidence for evidence in shapes if not reader(evidence)]
        assert 1000 < len(refused) < len(shapes) - 1000, "the shapes reach both answers"
        for evidence in refused:
            assert not reader(RULE.demo(evidence)), f"a refused credit passes: {evidence}"
    # Without the mark the placeholder disappears and the reference beside it passes.
    with mutated("names_placeholder", lambda _value: False):
        assert all(demo(RULE.demo(e)) for e in placeholders[:4]), "the mark keeps the credit refused"


def pack():
    """A pack that follows the rule."""
    return {
        "work": {
            "approvals": [{"id": ROW, "meta": {"target": "withheld", "evidence": [{"id": ROW}]}}],
            "approval_decisions": [{"approval_id": ROW, "via": {"channel": "mcp"}}],
            "cards": [
                {"id": ROW, "spec": None},
                {"id": ROW, "spec": {
                    "scenarios": [{"key": "the-list-decides", "verify": "FIXTURE.1"}],
                    "dod": [{"scenario": "the-list-decides", "verified": True, "source": "executed",
                             "evidence": [{"scenario": "FIXTURE.1", "run_id": ROW}]}],
                }},
            ],
        },
        "architecture": {"board_decisions": [{"id": ROW, "meta": {}, "decisions": [{"id": ROW}]}]},
        "msp": {"demo_credits": [{"id": ROW, "evidence": [{"ref": "placeholder"}]}]},
    }


def write(folder, sections, record=None):
    folder.mkdir(parents=True, exist_ok=True)
    for name, section in sections.items():
        (folder / f"{name}.json").write_text(json.dumps(section))
    (folder / "snapshot.js").write_text(f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n")
    if record is not None:
        (folder / "standards.json").write_text(json.dumps(record))
        (folder / "standards.js").write_text(f"window.CONVEYOR_STANDARDS = {json.dumps(record)};\n")


def run(*args, root=ROOT):
    done = subprocess.run(
        [sys.executable, "-I", str(root / CHECK), *map(str, args)], capture_output=True, text=True
    )
    output = done.stdout + done.stderr
    assert "Traceback" not in output, output
    assert SENTENCE not in output, "the check prints no value"
    return done.returncode, output


#: One broken rule per door: the section, the path to the object, the field and its value.
BREAKS = (
    ("work", ("approvals", 0, "meta"), "description", SENTENCE),
    ("work", ("approvals", 0, "meta"), "subject_id", SENTENCE),
    ("work", ("approvals", 0, "meta", "evidence", 0), "note", SENTENCE),
    ("work", ("approval_decisions", 0, "via"), "sender_ref", SENTENCE),
    ("work", ("cards", 1, "spec", "dod", 0, "evidence", 0), "note", SENTENCE),
    ("work", ("cards", 1, "spec", "dod", 0, "evidence", 0), "scenario", SENTENCE),
    ("work", ("cards", 1, "spec", "dod", 0), "source", SENTENCE),
    ("architecture", ("board_decisions", 0, "meta"), "reason", SENTENCE),
    ("architecture", ("board_decisions", 0, "decisions", 0), "note", SENTENCE),
    ("msp", ("demo_credits", 0, "evidence", 0), "note", SENTENCE),
    # An item without any reference goes as a whole, so the field that held it is named.
    ("msp", ("demo_credits", 0), "evidence", [SENTENCE]),
)


def appmeta_8():
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        write(tmp / "good", pack(), {"title": "Example"})
        code, output = run("--pack", tmp / "good")
        assert code == 0, output
        assert output.count("0 withheld fields") == 6, output

        for number, (section, path, field, value) in enumerate(BREAKS):
            sections = pack()
            target = sections[section]
            for step in path:
                target = target[step]
            target[field] = value
            write(tmp / f"broken-{number}", sections)
            code, output = run("--pack", tmp / f"broken-{number}")
            assert code == 1, f"{section} {path} {field}: {output}"
            assert f"FAIL {section}.json: 1 withheld" in output, output
            assert "FAIL snapshot.js: 1 withheld" in output, output
            # A marked item is named by the field that holds it.
            named = "evidence" if field == "scenario" else field
            assert named in output, f"the field is named: {output}"

        write(tmp / "record", pack(), {"rows": [{"proposed_input": SENTENCE}]})
        code, output = run("--pack", tmp / "record")
        assert code == 1 and "FAIL standards.json" in output and "FAIL standards.js:" in output, output

        # A field name is text too: one that does not look like a name is not repeated.
        named = pack()
        named["work"]["approvals"][0]["meta"][SENTENCE] = 1
        write(tmp / "named", named)
        code, output = run("--pack", tmp / "named")
        assert code == 1 and "(unnamed)" in output, output

        def gone(folder):
            (folder / "work.json").unlink()

        def truncated(folder):
            (folder / "msp.json").write_text('{"demo_credits": [')

        def page(folder):
            (folder / "architecture.json").write_text("<html>sign in</html>")

        def array(folder):
            (folder / "work.json").write_text("[]")

        def rows(folder):
            (folder / "msp.json").write_text('{"demo_credits": {}}')

        def script(folder):
            (folder / "snapshot.js").write_text("window.CONVEYOR_SNAPSHOT = {};\n")

        for spoil in (gone, truncated, page, array, rows, script):
            folder = tmp / spoil.__name__
            write(folder, pack())
            spoil(folder)
            code, output = run("--pack", folder)
            assert code == 1 and "FAIL" in output, f"{spoil.__name__}: {output}"
        code, output = run("--pack", tmp / "no-such-folder")
        assert code == 1 and output.count("FAIL") == 4, output

        # The list decides: without it nothing passes, and a line more lets one field more through.
        empty = tmp / "empty.txt"
        empty.write_text("# nothing\n")
        assert run("--pack", tmp / "good", "--list", empty)[0] == 2
        longer = tmp / "longer.txt"
        longer.write_text((ROOT / LIST).read_text() + "\nmeta field_of_tomorrow uuid\n")
        sections = pack()
        sections["work"]["approvals"][0]["meta"]["field_of_tomorrow"] = ROW
        write(tmp / "tomorrow", sections)
        assert run("--pack", tmp / "tomorrow")[0] == 1
        assert run("--pack", tmp / "tomorrow", "--list", longer)[0] == 0


CALL = "check-public-approval-meta.py"
#: The publish paths, with the command that publishes in each.
PATHS = {
    ".github/workflows/publish-pack.yml": "git push",
    ".github/workflows/publish-record.yml": "git push",
    "docs/design/scripts/publish-data.sh": 'if [ "$data_only" = 1 ]; then',
}


def wired(text, publishes):
    """Whether a live, unmasked call of the check stands before the first publishing command."""
    lines = [line.strip() for line in text.splitlines()]
    live = [(n, line) for n, line in enumerate(lines) if line and not line.startswith("#")]
    calls = [
        n for n, line in live
        if re.fullmatch(r"(?:run: )?python3 -I \S*" + re.escape(CALL) + r'"? --pack \S+', line)
    ]
    published = [n for n, line in live if publishes in line]
    assert published, f"no {publishes!r} in the publish path"
    return bool(calls) and calls[0] < published[0]


def appmeta_9():
    for name, publishes in PATHS.items():
        text = (ROOT / name).read_text()
        assert wired(text, publishes), f"{name}: the check does not run before {publishes!r}"
        lines = text.splitlines(keepends=True)
        without = "".join(line for line in lines if CALL not in line)
        assert not wired(without, publishes), f"{name}: the call is what counts"
        masked = "".join(
            line.rstrip("\n") + " || true\n" if CALL in line else line for line in lines
        )
        assert not wired(masked, publishes), f"{name}: a masked call does not count"
    # The script that builds the bundle stops at a finding.
    head = (ROOT / "docs/design/scripts/publish-data.sh").read_text().split(CALL)[0]
    assert re.search(r"^set -euo pipefail$", head, re.M), "publish-data.sh stops at a failure"


@contextlib.contextmanager
def served(folder, answer=None):
    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(folder), **kwargs)

        def do_GET(self):
            seen.append((self.path, self.headers.get("Authorization"), self.headers.get("Cookie")))
            special = (answer or {}).get(self.path.rsplit("/", 1)[-1])
            if special is None:
                super().do_GET()
                return
            status, headers, body = special
            self.send_response(status)
            for header in headers:
                self.send_header(*header)
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_args):
            pass

    seen = []
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}", seen
    finally:
        server.shutdown()
        server.server_close()


def appmeta_10():
    with tempfile.TemporaryDirectory() as tmp:
        site = Path(tmp)
        data = site / "design/data"
        write(data, pack(), {"title": "Example"})
        with served(site) as (base, seen):
            code, output = run("--base-url", base)
            assert code == 0, output
            assert output.count("0 withheld fields") == 6, output
            assert len(seen) == 6, seen
            assert all(auth is None and cookie is None for _path, auth, cookie in seen), seen
        login = (302, [("Location", "/design/data/msp.json")], b"")
        page = (200, [("Content-Type", "text/html")], b"<html>sign in</html>")
        for answer in ((404, [], b""), (500, [], b""), login, page):
            with served(site, {"work.json": answer}) as (base, _seen):
                code, output = run("--base-url", base)
                assert code == 1 and "FAIL work.json" in output, output
        broken = pack()
        broken["architecture"]["board_decisions"][0]["meta"]["reason"] = SENTENCE
        write(data, broken, {"title": "Example"})
        with served(site) as (base, _seen):
            code, output = run("--base-url", base)
            assert code == 1 and "FAIL architecture.json: 1 withheld field(s): reason x1" in output, output
        (data / "standards.json").unlink()
        write(data, pack())
        with served(site) as (base, _seen):
            code, output = run("--base-url", base)
            assert code == 1 and "FAIL standards.json: HTTP 404" in output, output


SCENARIOS = {
    "APPMETA.6": appmeta_6,
    "APPMETA.7": appmeta_7,
    "APPMETA.8": appmeta_8,
    "APPMETA.9": appmeta_9,
    "APPMETA.10": appmeta_10,
}
wanted = sys.argv[2:] or list(SCENARIOS)
unknown = [name for name in wanted if name not in SCENARIOS]
if unknown:
    print(f"usage: public_approval_meta.sh [{' | '.join(SCENARIOS)}]", file=sys.stderr)
    sys.exit(2)
failed = False
for name in wanted:
    try:
        SCENARIOS[name]()
        print(f"ok: {name}")
    except AssertionError as error:
        failed = True
        print(f"FAIL: {name}: {error}")
sys.exit(1 if failed else 0)
PY
