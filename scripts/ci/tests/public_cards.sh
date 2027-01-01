#!/usr/bin/env bash
# Card text is published by a reviewed rule (the card part of #4599).
#
# @verify=CARDTEXT.6 a stored pack that breaks the rule, or cannot be read, is refused
# @verify=CARDTEXT.8 a withheld card makes no closure check milder
# @verify=CARDTEXT.11 a reviewed card that changed, was withheld or is gone fails the check
#
# Each scenario also runs with the rule broken, and must then fail: a check that stays green
# without the rule proves nothing. Every value here is made up. The projection itself is tested in
# crates/store/tests/snapshot_card_text.rs.
#
# Usage: bash scripts/ci/tests/public_cards.sh [CARDTEXT.6 | CARDTEXT.8 | CARDTEXT.11]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)" || exit 1
exec python3 -I - "$root" "$@" <<'PY'
import copy
import json
import importlib.util
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(sys.argv[1])
CALL = "check-public-cards.py"
CHECK = ROOT / "scripts/ci" / CALL
SECRET = "Quillon Vastergard"
TYPES = "crates/store/src/public_card_types.txt"
REVIEWED = "crates/store/src/public_reviewed_cards.txt"
MEMBER = "member-1"
CHORE, LEAD_TYPE, INCIDENT = "type-chore", "type-lead", "type-incident"


def hidden(card, card_type=None, **extra):
    return {"id": card, "board_id": "b1", "list_id": "l1", "card_type_id": card_type,
            "parent_card_id": None, "archived_at": None, "name": None, "task_lists": [],
            "withheld": True, **extra}


def shown(card, card_type=CHORE, name="Sweep"):
    return {"id": card, "board_id": "b1", "list_id": "l1", "card_type_id": card_type,
            "archived_at": None, "name": name, "created_by": MEMBER}


def pack():
    return {
        "work": {
            "card_text_rule": "card-text/v1",
            "boards": [{"id": "b1", "project_id": "p1"}],
            "card_types": [{"id": CHORE, "code": "development_chore"},
                           {"id": LEAD_TYPE, "code": "crm_lead"},
                           {"id": INCIDENT, "code": "incident"}],
            "cards": [shown("c1"), hidden("c2"), hidden("c3", CHORE, scenarios_withheld=2),
                      shown("i1", INCIDENT, "Outage"), hidden("i2", INCIDENT)],
            "runs": [], "run_steps": [],
            "people": [{"id": MEMBER, "kind": "human"}, {"id": "agent-1", "kind": "agent"}],
        },
        "msp": {"wbs_nodes": [{"id": "n1", "card_id": "planned"}]},
        "ops": {"incidents": [
            {"id": "i1", "board_id": "b1", "name": "Outage", "service": "api"},
            {"id": "i2", "board_id": "b1", "created_at": "2026-12-01T00:00:00Z", "name": None,
             "service": None, "withheld": True},
        ]},
    }


def write(folder, sections, script=None):
    folder.mkdir(parents=True, exist_ok=True)
    for name in ("work", "ops", "msp"):
        (folder / f"{name}.json").write_text(json.dumps(sections[name]))
    (folder / "snapshot.js").write_text(
        f"window.CONVEYOR_SNAPSHOT = {json.dumps(script or sections)};\n")


def checkout(folder, reviewed=""):
    """The check in a repository whose list of reviewed cards is the given one."""
    for name in (f"scripts/ci/{CALL}", "scripts/ci/public_pack.py", TYPES):
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / name, folder / name)
    (folder / REVIEWED).write_text("# made up\n" + reviewed)
    return folder / "scripts/ci" / CALL


def run(folder, check=None, *more):
    with tempfile.TemporaryDirectory() as name:
        check = check or checkout(Path(name))
        done = subprocess.run([sys.executable, "-I", str(check), "--pack", str(folder), *more],
                              capture_output=True, text=True, check=False)
    output = done.stdout + done.stderr
    assert SECRET not in output, "the check prints a value"
    return done.returncode, output


def cards(*rows):
    return lambda p: p["work"]["cards"].extend(rows)


BROKEN = {
    "a pack from before the rule": lambda p: p["work"].pop("card_text_rule"),
    "another rule": lambda p: p["work"].update(card_text_rule="card-text/v0"),
    "an unreviewed type with text": cards(shown("c9", LEAD_TYPE, SECRET)),
    "an unknown type with text": cards(shown("c9", "type-nobody-knows", SECRET)),
    "no type with text": cards(shown("c9", None, SECRET)),
    "no creator with text": cards({**shown("c9", name=SECRET), "created_by": None}),
    "an agent as the creator, with text": cards(
        {**shown("c9", name=SECRET), "created_by": "agent-1"}),
    "a withheld card with its name": cards({**hidden("c9"), "name": SECRET}),
    "a withheld card with one field more": cards(hidden("c9", assignee_name=SECRET)),
    "a withheld card with text for a number": cards(hidden("c9", scenarios_withheld=SECRET)),
    "a withheld card with tasks": cards({**hidden("c9"), "task_lists": [{"name": SECRET}]}),
    "a withheld card marked false": cards({**hidden("c9"), "withheld": False}),
    "a withheld card with an unreviewed type": cards(hidden("c9", LEAD_TYPE)),
    "an incident of a withheld card": lambda p: p["ops"]["incidents"][1].update(name=SECRET),
    "an incident of an unknown card": lambda p: p["ops"]["incidents"].append(
        {"id": "i9", "board_id": "b1", "name": SECRET}),
    "no cards": lambda p: p["work"].pop("cards"),
    "no incidents": lambda p: p["ops"].pop("incidents"),
}


def cardtext_6():
    with tempfile.TemporaryDirectory() as name:
        tmp = Path(name)
        write(tmp / "good", pack())
        code, output = run(tmp / "good")
        assert code == 0 and output.count("2 described, 3 withheld") == 2, output
        # An agent's card with a plan node, a programme key or a spec has a known origin.
        origins = pack()
        by_agent = {"created_by": "agent-1"}
        cards({**shown("planned"), **by_agent}, {**shown("c7"), **by_agent, "unit_key": "U-1"},
              {**shown("c8"), **by_agent, "spec": {"scenarios": []}})(origins)
        write(tmp / "origins", origins)
        code, output = run(tmp / "origins")
        assert code == 0 and output.count("5 described, 3 withheld") == 2, output
        for number, (what, spoil) in enumerate(BROKEN.items()):
            broken = pack()
            spoil(broken)
            write(tmp / f"files-{number}", broken)
            code, output = run(tmp / f"files-{number}")
            assert code == 1 and output.count("FAIL") == 2, f"{what}: {output}"
            # The bundle the pages load is read on its own.
            write(tmp / f"script-{number}", pack(), broken)
            code, output = run(tmp / f"script-{number}")
            assert code == 1 and "ok   the files" in output, f"{what}, in the script: {output}"
        for file in ("work.json", "ops.json", "msp.json", "snapshot.js"):
            for text in (None, "[]", "<html>sign in</html>", '{"work":'):
                folder = tmp / f"{file}-{text and len(text)}"
                write(folder, copy.deepcopy(pack()))
                (folder / file).unlink()
                if text is not None:
                    (folder / file).write_text(text)
                assert run(folder)[0] == 1, f"{file} as {text!r} passes"


def cardtext_8():
    sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts/ci")]
    import claim_truth

    with tempfile.TemporaryDirectory() as name:
        data = Path(name) / "docs/design/data"
        sections = pack()
        write(data, sections)
        (data / "programme.json").write_text(
            json.dumps({"projects": [{"id": "p1", "key": "CARDS"}]}))
        problems = claim_truth.project_scenario_run_problems(Path(name), "CARDS")
        assert len(problems) == 1 and "c3 has 2 scenario(s)" in problems[0], problems
        # The count is what keeps the check red: the same pack without it has nothing to prove.
        del sections["work"]["cards"][2]["scenarios_withheld"]
        write(data, sections)
        assert claim_truth.project_scenario_run_problems(Path(name), "CARDS") == []


def cardtext_11():
    spec = importlib.util.spec_from_file_location("check_public_cards", CHECK)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    # The same text and the same checksum as in crates/store/src/public_card_text.rs.
    text = ["Sweep \u2014 \"caf\u00e9\"\n", None, "sev2", {"b": 1, "a": [76]}, None, None, 0, None]
    assert module.text_checksum(text) == "37ff80ed1d55276050e43775076711cd03dd4fd8ce9ac0ab7836abdbc59e7ff5"
    # The committed list is well-formed; the check refuses a line it cannot read.
    assert isinstance(module.reviewed_cards(ROOT / REVIEWED), dict)

    chore, outage = f"{1:036x}".replace("0", "a"), f"{2:036x}".replace("0", "b")

    def reviewed_pack():
        sections = pack()
        for row in (shown(chore), shown(outage, INCIDENT, "Drill")):
            sections["work"]["cards"].append({**row, "created_by": None})
        sections["ops"]["incidents"].append(
            {"id": outage, "board_id": "b1", "name": "Drill", "service": "api"})
        return sections

    def card(sections, wanted):
        return next(row for row in sections["work"]["cards"] if row["id"] == wanted)

    changes = {
        "another name": lambda p: card(p, chore).update(name=SECRET),
        "a new field with text": lambda p: card(p, chore).update(note=SECRET),
        "a list of tasks": lambda p: card(p, chore).update(task_lists=[{"name": SECRET}]),
        "another incident text": lambda p: p["ops"]["incidents"][-1].update(service=SECRET),
        "withheld": lambda p: p["work"]["cards"].__setitem__(-2, hidden(chore, CHORE)),
        "gone": lambda p: p["work"]["cards"].remove(card(p, chore)),
    }
    with tempfile.TemporaryDirectory() as name:
        tmp = Path(name)
        write(tmp / "good", reviewed_pack())
        assert run(tmp / "good")[0] == 1, "a card of unknown origin passes without a review"
        code, output = run(tmp / "good", None, "--review", chore, outage)
        assert code == 0, output
        lines = "".join(f"{line} 2026-12-31 reader\n" for line in output.splitlines())
        check = checkout(tmp / "repo", lines)
        code, output = run(tmp / "good", check)
        assert code == 0 and output.count("4 described, 3 withheld") == 2, output
        for what, change in changes.items():
            broken = reviewed_pack()
            change(broken)
            write(tmp / what, broken)
            code, output = run(tmp / what, check)
            assert code == 1 and "a reviewed card" in output, f"{what}: {output}"
        for line in ("not a line", lines.splitlines()[0], f"{chore} {'0' * 64}"):
            check = checkout(tmp / "repo", f"{lines}{line}\n")
            assert run(tmp / "good", check)[0] == 2, f"a list with {line!r} is read"


SCENARIOS = {"CARDTEXT.6": cardtext_6, "CARDTEXT.8": cardtext_8,
             "CARDTEXT.11": cardtext_11}
wanted = sys.argv[2:] or list(SCENARIOS)
if any(name not in SCENARIOS for name in wanted):
    print(f"usage: public_cards.sh [{' | '.join(SCENARIOS)}]", file=sys.stderr)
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
