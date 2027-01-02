#!/usr/bin/env bash
# #4720 — approval evidence is public when its card shows a known origin.
#
# Usage: bash scripts/ci/tests/public_approval_meta.sh [APPMETA.<n>]   (without a number: all)
#
# @verify=APPMETA.6  a closure approval with a wrong or a withheld target is refused
# @verify=APPMETA.7  a demo credit with placeholder evidence stays refused
# @verify=APPMETA.8  a pack with approval evidence that breaks the rule is reported
# @verify=MAINPUSH.6 the closure review of a decision is named without its hash, the member or the route
# @verify=APPMETA.19 the push step refuses a pack that breaks the rule
#
# Every value here is made up. The push runs in the sandbox of pack_publication.sh, against a local
# remote. The projection itself is tested in crates/store/tests/snapshot_approval_meta.rs.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/public-approval-meta.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE PUBLIC_PACK_PRIVATE_NAMES PACK_DATA_REF
python3 -I - "$root" "$tmp" "${1:-}" <<'PY'
import random
import sys
from pathlib import Path

box_source = (Path(sys.argv[1]) / "scripts/ci/tests/pack_publication.sh").read_text()
exec(compile(box_source.split("<<'PY'\n", 1)[1].split("\nSCENARIOS = {", 1)[0], "pack_publication", "exec"))

COMMAND = "scripts/ci/check-public-approval-meta.py"
SENTENCE = "a made-up sentence nobody reviewed"
PROJECT = "11111111-1111-4111-8111-111111111111"
ROW = "22222222-2222-4222-8222-222222222222"
REQUESTER = "33333333-3333-4333-8333-333333333333"
APPROVER = "44444444-4444-4444-8444-444444444444"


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


check = load(ROOT / COMMAND, "public_approval_meta")
RULE = check.Rule((ROOT / "crates/store/src/public_approval_meta.txt").read_text())


def published(door, value, shown=False):
    return getattr(RULE, door)(value, shown, set())


def shared_cases():
    """The cases that the exporter answers in its own unit test: one rule, two readers."""
    cases = json.loads((ROOT / "crates/store/tests/public_approval_meta_cases.json").read_text())
    assert cases, "no shared cases"
    for case in cases:
        for origin, shown in (("shown", True), ("unknown", False)):
            if origin not in case:
                continue
            unknown = set()
            got = getattr(RULE, case["door"])(case["in"], shown, unknown)
            assert got == case[origin], f"{case['name']} ({origin}): {got}"
            assert sorted(unknown) == case["unknown_fields"], f"{case['name']} ({origin}): {sorted(unknown)}"
            again = published(case["door"], got, shown)
            assert again == got, f"{case['name']} ({origin}): a second pass changes the answer"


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


def closure_target(_make_box):
    shared_cases()
    right = {"target": f"project/{PROJECT}/close"}
    for shown in (True, False):
        assert closure(published("meta", right, shown)), "the project's own target closes it"
        for target in (f"project/{ROW}/close", SENTENCE, "host/example/unit/example/restart", 7, {"note": SENTENCE}):
            assert not closure({"target": target}), f"the stored gate is refused: {target}"
            assert not closure(published("meta", {"target": target}, shown)), f"the published gate passes: {target}"
    assert published("meta", {"target": SENTENCE}) == {"target": "withheld"}
    # Without the mark the target would be absent, and the closure check passes an absent target.
    assert closure({}), "the mark is what keeps the gate refused"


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


def placeholder_evidence(_make_box):
    good = [{"ref": "docs/example/file.md", "note": SENTENCE}]
    assert demo(good) and demo(published("demo", good)), "a credit with a reference stays accepted"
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
        for shown in (True, False):
            assert not demo(published("demo", evidence, shown)), f"the published credit passes: {evidence}"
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
            for shown in (True, False):
                assert not reader(published("demo", evidence, shown)), f"a refused credit passes: {evidence}"


HIDDEN_CARD = "cccccccc-cccc-4ccc-8ccc-cccccccccccc"


def evidence_pack():
    """A pack that follows the rule: one approval of a described card and one of a withheld card."""
    content = pack()
    work = content["data"]["work.json"]
    work["cards"].append({"id": HIDDEN_CARD, "board_id": "b", "list_id": "l", "card_type_id": None,
                          "parent_card_id": None, "archived_at": None, "name": None, "task_lists": [],
                          "withheld": True, "scenarios_withheld": 1})
    work["cards"][0]["spec"] = {"scenarios": [{"key": "one"}], "dod": [
        {"scenario": "one", "verified": True, "source": "executed", "evidence": [{"run_id": ROW}]}]}
    work["approvals"] = [
        {"id": ROW, "card_id": "card-0", "gate": "deploy", "meta": {"description": SENTENCE}},
        {"id": REQUESTER, "card_id": HIDDEN_CARD, "gate": "deploy", "meta": {"description": "withheld"}}]
    work["approval_decisions"] = [{"approval_id": ROW, "via": {"channel": "mcp", "delegation_ref": SENTENCE}},
                                  {"approval_id": REQUESTER, "via": {"channel": "mcp"}}]
    content["data"]["architecture.json"]["board_decisions"] = [
        {"id": APPROVER, "gate": "other", "meta": {"reason": "withheld"}, "decisions": [{"note": "withheld"}]}]
    content["data"]["msp.json"]["demo_credits"] = [{"id": PROJECT, "evidence": [{"ref": "withheld"}]}]
    return sync(content)


def sync(content):
    sections = {name.removesuffix(".json"): value for name, value in content["data"].items()
                if name.endswith(".json") and name != "manifest.json"}
    content["data"]["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n"
    return content


def spoiled(section, path, value):
    """The pack with one value set; the path starts at the section."""
    content = evidence_pack()
    place = content["data"][f"{section}.json"]
    for step in path[:-1]:
        place = place[step]
    place[path[-1]] = value
    return sync(content)


# What breaks the rule: the finding, the section, the path and the value.
BREAKS = (
    ("approval.meta .brand_new: an unknown field", "work", ("approvals", 0, "meta", "brand_new"), SENTENCE),
    ("approval.meta .evidence.brand_new: an unknown field", "work",
     ("approvals", 0, "meta", "evidence"), {"brand_new": SENTENCE}),
    ("via: text or a sender without a shown origin", "work", ("approval_decisions", 0, "via", "sender_ref"), SENTENCE),
    ("via: text or a sender without a shown origin", "work",
     ("approval_decisions", 0, "via", "agent_setting"), {"set_by": SENTENCE}),
    ("approval.meta: text or a sender without a shown origin", "work",
     ("approvals", 1, "meta", "description"), SENTENCE),
    ("via: text or a sender without a shown origin", "work",
     ("approval_decisions", 1, "via", "delegation_ref"), SENTENCE),
    ("board decision meta: text", "architecture", ("board_decisions", 0, "meta", "reason"), SENTENCE),
    ("a note without a shown origin", "architecture", ("board_decisions", 0, "decisions", 0, "note"), SENTENCE),
    ("demo credit: text", "msp", ("demo_credits", 0, "evidence", 0, "ref"), SENTENCE),
    ("definition of done .evidence[].brand_new", "work",
     ("cards", 0, "spec", "dod", 0, "evidence", 0, "brand_new"), SENTENCE),
)


def command(box, content):
    folder = box.home / "pack"
    shutil.rmtree(folder, ignore_errors=True)
    for half, files in content.items():
        (folder / half).mkdir(parents=True)
        for name, value in files.items():
            (folder / half / name).write_text(value if isinstance(value, str) else json.dumps(value))
    result = sh("python3", "-I", str(ROOT / COMMAND), "--pack", str(folder / "data"), ok=False)
    assert SENTENCE not in result[1], "the command prints a value"
    return result


def broken_pack(make_box):
    box = make_box()
    passed(command(box, evidence_pack()), "ok   the files: 1 approval(s) shown, 2 withheld", "ok   snapshot.js")
    for finding, section, path, value in BREAKS:
        result = command(box, spoiled(section, path, value))
        stopped(result, "FAIL the files", "FAIL snapshot.js", " x1")
        assert finding in result[1], f"{finding}: {result[1]}"
    for name in ("work.json", "architecture.json", "msp.json", "programme.json", "snapshot.js"):
        for text in (None, "[]", "<html>sign in</html>", '{"approvals":'):
            content = evidence_pack()
            content["data"][name] = text or ""
            stopped(command(box, content), f"FAIL {name}: cannot be read")


def push_refuses(make_box):
    box = make_box()
    named = evidence_pack()
    named["data"]["work.json"]["cards"][-1]["name"] = SENTENCE
    finding, section, path, value = BREAKS[0]
    for content, part, kind in ((sync(named), "cards", "a withheld card with more than its structure"),
                                (spoiled(section, path, value), "approval-meta", finding)):
        result = box.push(content)
        stopped(result, kind, f"nothing was pushed; the bundle does not follow the rule ({part})")
        assert SENTENCE not in result[1], "the push step prints a value"
        assert box.staged() == "", kind
    passed(box.push(evidence_pack()), "push-pack-data: pushed")
    assert box.staged()


SCENARIOS = {6: closure_target, 7: placeholder_evidence, 8: broken_pack, 19: push_refuses}
chosen = [number for number in SCENARIOS if ONLY in ("", f"APPMETA.{number}")]
if not chosen:
    sys.exit(f"public_approval_meta: unknown scenario {ONLY!r}")
failed = 0
for number in chosen:
    try:
        SCENARIOS[number](lambda number=number: Box(f"a{number}"))
        print(f"ok: APPMETA.{number}", flush=True)
    except Exception as error:  # the other scenarios still run
        failed += 1
        print(f"FAIL: APPMETA.{number}: {type(error).__name__}: {error}", file=sys.stderr, flush=True)
sys.exit(1 if failed else 0)
PY
