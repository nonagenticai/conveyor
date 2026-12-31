#!/usr/bin/env bash
# The public projection's reviewed-column guard (#4599).
#
# @verify=PUBPROJ.5 the committed projection passes, and a source that publishes a new free-text
#                   column, identifier, JSON key or whole table row is refused by name, also when
#                   it is in a function of another module or takes over a reviewed name
# @verify=PUBPROJ.6 a stored pack is refused when it has no rule stamp, when it holds a customer's
#                   project, when a row that names withheld work or lies beside leads without a
#                   link to the plan carries text, or when it cannot be read; a filtered pack passes
# @verify=PUBPROJ.7 every publish path is run with stub commands: when the check fails nothing is
#                   published, when it passes the publish goes on, and a disabled check is noticed
#
# Usage: bash scripts/ci/tests/public_projection.sh [PUBPROJ.5|PUBPROJ.6|PUBPROJ.7]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
CHECK="$ROOT/scripts/ci/check-public-projection.py"
SOURCE="$ROOT/crates/store/src/snapshot.rs"
case "${1:-}" in
  ""|PUBPROJ.5|PUBPROJ.6|PUBPROJ.7) ;;
  *) echo "usage: $0 [PUBPROJ.5|PUBPROJ.6|PUBPROJ.7]" >&2; exit 2 ;;
esac
tmp="$(mktemp -d "${TMPDIR:-/tmp}/public-projection.XXXXXX")"
trap 'rm -r "$tmp"' EXIT
fail=0

projected_columns() {
if ! python3 "$CHECK"; then
  echo "FAIL: PUBPROJ.5 the committed projection has an unreviewed column"
  fail=1
fi

# refuses NAME ANCHOR REPLACEMENT EXPECTED — mutate one line of the source; the check must exit 1
# and name the finding. An anchor that no longer occurs exactly once is a broken fixture.
refuses() {
  local out rc=0
  if ! python3 - "$SOURCE" "$tmp/source.rs" "$2" "$3" <<'PY'
import sys
source, target, anchor, replacement = sys.argv[1:]
text = open(source, encoding="utf-8").read()
if text.count(anchor) != 1:
    sys.exit(f"the anchor occurs {text.count(anchor)} times: {anchor}")
open(target, "w", encoding="utf-8").write(text.replace(anchor, replacement))
PY
  then
    echo "FAIL: PUBPROJ.5 $1: the mutation did not apply"
    fail=1
    return
  fi
  out="$(python3 "$CHECK" --source "$tmp/source.rs")" || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"$4"* ]]; then
    echo "FAIL: PUBPROJ.5 $1: exit $rc, expected 1 and: $4"
    fail=1
  else
    echo "ok: PUBPROJ.5 $1 is refused"
  fi
}

# shellcheck disable=SC2016 # the backticks are the check's own output, not a command
{
refuses "a new card column" \
  'c.list_changed_at, c.created_by,' 'c.list_changed_at, c.created_by, c.description,' \
  '`cards`: column `description` is not reviewed'
refuses "a column under a reviewed name" \
  'c.list_changed_at, c.created_by,' 'c.list_changed_at, c.created_by, c.description AS name,' \
  '`cards`: column `description AS name` is not reviewed'
refuses "a column under a structural name" \
  'c.list_changed_at, c.created_by,' 'c.list_changed_at, c.created_by, c.description::text AS status,' \
  '`cards`: column `description AS status` is not reviewed'
refuses "a column under a reviewed JSON key" \
  "'axis_b', e.axis_b, 'value', e.value," "'axis_b', e.axis_b, 'value', e.notes," \
  '`architecture_artifacts`: column `notes AS value` is not reviewed'
refuses "a column inside a longer expression" \
  'c.list_changed_at, c.created_by,' \
  "c.list_changed_at, c.created_by, c.name || ' ' || c.description AS name," \
  '`cards`: column `description AS name` is not reviewed'
refuses "a column inside a function" \
  'c.list_changed_at, c.created_by,' \
  'c.list_changed_at, c.created_by, COALESCE(c.description, c.name) AS name,' \
  '`cards`: column `description AS name` is not reviewed'
refuses "a changed column under a structural name" \
  'c.list_changed_at, c.created_by,' \
  'c.list_changed_at, c.created_by, left(upper(c.description), 90) AS noted_at,' \
  '`cards`: column `description AS noted_at` is not reviewed'
refuses "a column in one branch of a CASE" \
  'c.list_changed_at, c.created_by,' \
  'c.list_changed_at, c.created_by, CASE WHEN true THEN c.description END AS status,' \
  '`cards`: column `description AS status` is not reviewed'
refuses "a new meta key" \
  "c.meta ->> 'plan' AS plan," "c.meta ->> 'plan' AS plan, c.meta ->> 'email' AS email," \
  '`cards`: column `email` is not reviewed'
refuses "a new JSON key" \
  "'axis_b', e.axis_b, 'value', e.value," "'axis_b', e.axis_b, 'value', e.value, 'notes', e.notes," \
  '`architecture_artifacts`: column `notes` is not reviewed'
refuses "a telephone number" \
  "c.meta ->> 'plan' AS plan," "c.meta ->> 'plan' AS plan, c.meta ->> 'phone_number' AS phone_number," \
  '`cards`: `phone_number` is not a reviewed identifier'
refuses "an external id" \
  "c.meta ->> 'plan' AS plan," "c.meta ->> 'plan' AS plan, c.meta ->> 'tax_id' AS tax_id," \
  '`cards`: `tax_id` is not a reviewed identifier'
refuses "a whole table row" \
  'SELECT id, code, label, definition, is_active, version' 'SELECT *' \
  '`card_types`: whole-row publication'
}

# The same guard over a function of another module that the snapshot calls.
local out rc=0
cp -R "$ROOT/crates/store/src" "$tmp/modules"
python3 - "$tmp/modules/organisation.rs" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
anchor = "SELECT id, name, industry_id, ordinal, is_primary"
if text.count(anchor) != 1:
    sys.exit("the anchor in organisation.rs moved")
open(sys.argv[1], "w", encoding="utf-8").write(text.replace(anchor, anchor + ", contact_email"))
PY
out="$(python3 "$CHECK" --modules "$tmp/modules")" || rc=$?
# shellcheck disable=SC2016
if [ "$rc" -ne 1 ] || [[ "$out" != *'`organisation::organisation_json_tx`: column `contact_email`'* ]]; then
  echo "FAIL: PUBPROJ.5 a column in another module: exit $rc"
  fail=1
else
  echo "ok: PUBPROJ.5 a column in another module is refused"
fi

# refuses_in_module NAME FILE ANCHOR REPLACEMENT EXPECTED — patch one module file in a fresh
# copy of the store sources; the check must exit 1 and name the query and column.
refuses_in_module() {
  local name="$1" file="$2" anchor="$3" replacement="$4" expected="$5"
  local dir="$tmp/modules-$RANDOM-$RANDOM" out rc=0
  cp -R "$ROOT/crates/store/src" "$dir"
  if ! python3 - "$dir/$file" "$anchor" "$replacement" <<'PY'
import sys
path, anchor, replacement = sys.argv[1:]
text = open(path, encoding="utf-8").read()
if text.count(anchor) != 1:
    sys.exit(f"the anchor occurs {text.count(anchor)} times: {anchor}")
open(path, "w", encoding="utf-8").write(text.replace(anchor, replacement))
PY
  then
    echo "FAIL: PUBPROJ.5 $name: the mutation did not apply"
    fail=1
    return
  fi
  out="$(python3 "$CHECK" --modules "$dir")" || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"$expected"* ]]; then
    echo "FAIL: PUBPROJ.5 $name: exit $rc, expected 1 and: $expected"
    fail=1
  else
    echo "ok: PUBPROJ.5 $name is refused"
  fi
}

# The whole card-text query of public_rows::scope_tx is read past `IS NOT DISTINCT FROM`,
# including its own expressions and every column after that predicate.
# shellcheck disable=SC2016
{
refuses_in_module "a column in the card text query" public_rows.rs \
  "s.story_action, s.story_benefit, s.feature, s.dor::text," \
  "s.story_action, s.story_benefit, s.feature, s.dor::text, s.secret_note," \
  '`public_rows::scope_tx`: column `secret_note AS published_text` is not reviewed'
refuses_in_module "a column after the DISTINCT FROM card predicate" public_rows.rs \
  "(p.meta -> 'test_row') IS NOT DISTINCT FROM 'true'::jsonb AS is_test," \
  "(p.meta -> 'test_row') IS NOT DISTINCT FROM 'true'::jsonb AS is_test,
                c.secret_column AS extra_text," \
  '`public_rows::scope_tx`: column `secret_column AS extra_text` is not reviewed'
refuses_in_module "a telephone number in the card text query" public_rows.rs \
  "c.meta ->> 'plan', s.story_persona," \
  "c.meta ->> 'plan', c.meta ->> 'phone_number' AS phone_number, s.story_persona," \
  '`public_rows::scope_tx`: `phone_number` is not a reviewed identifier'
}
}

# PUBPROJ.6 — one filtered pack, then one defect at a time. Names are invented.
stored_pack() {
  python3 - "$ROOT/scripts/ci/check-public-pack.py" "$tmp/packs" <<'PY'
import json, subprocess, sys
from pathlib import Path

check, base = sys.argv[1], Path(sys.argv[2])
STAMP = {"public_projection": "public-projection/v1"}
SECRET = "Quillon Vastergard"


def uid(n):
    return f"00000000-0000-7000-8000-{n:012d}"


# A shown card, a withheld one, its run, its plan node with a child, a plain node, a customer's
# project (CLOSED, absent but for its id) beside a public standalone one, and a programme project
# that holds leads (LEADS) with a planned card, a registered output and one row without a link.
CARD, LEAD, RUN, NODE, CHILD, PLAIN, OPEN, CLOSED, SOLO = map(uid, range(1, 10))
CHORE, CRM, COACH, BOARD, CLOSED_BOARD, SOLO_BOARD = map(uid, range(20, 26))
LEADS, LEADS_BOARD, LEADS_NODE, PLANNED, OUTPUT, LOOSE, CONTRACT, REVIEW = map(uid, range(60, 68))
SHOWN = {"id": CARD, "board_id": BOARD, "card_type_id": CHORE, "parent_card_id": None,
         "name": "Chore"}
HIDDEN = {"id": LEAD, "board_id": BOARD, "list_id": uid(30), "card_type_id": None,
          "parent_card_id": None, "archived_at": None, "name": None, "task_lists": [],
          "withheld": True}


def pack():
    files = {name: dict(STAMP) for name in (
        "organisation", "config", "compliance", "measure", "delivery", "proofs", "secrets")}
    bare = {"title": None, "status": "open", "withheld": True}
    files["programme"] = {**STAMP, "projects": [
        {"id": OPEN, "key": "OPEN", "programme_id": uid(40), "meta": {}},
        {"id": SOLO, "key": "SOLO", "programme_id": None},
        {"id": LEADS, "key": "LEADS", "programme_id": uid(40), "project_type_code": "crm",
         "work_withheld": True, "meta": {}},
    ], "withheld_projects": [CLOSED]}
    files["msp"] = {
        **STAMP,
        "lessons": [{"id": uid(41), "statement": None, "evidence": [], "meta": {}}],
        "wbs_nodes": [
            {"id": NODE, "project_id": OPEN, "parent_id": None, "card_id": LEAD, **bare},
            {"id": CHILD, "project_id": OPEN, "parent_id": NODE, "card_id": None, **bare},
            {"id": PLAIN, "project_id": OPEN, "parent_id": None, "card_id": CARD, "title": "Plan"},
            {"id": LEADS_NODE, "project_id": LEADS, "parent_id": None, "card_id": PLANNED,
             "title": "Intake"},
        ],
        "programme_baselines": [{"id": uid(70), "snapshot": {"projects": [{"id": OPEN,
                                                                           "key": "OPEN"}]}}],
        "hierarchy": {"schema": "x", "projects": {OPEN: {"name": "Open", "work_packages": [
            {"id": NODE, "card_id": LEAD, "title": None, "status": "open"},
            {"id": PLAIN, "card_id": CARD, "title": "Plan", "status": "open"}]}}},
        "project_baselines": [{"id": uid(42), "project_id": OPEN, "taken_by": uid(47),
                               "taken_by_name": "Ada",
                               "snapshot": {"wbs": [{"id": NODE, "title": None}], "register": []}}],
        "register_items": [
            {"id": uid(71), "project_id": LEADS, "title": "Risk", "links": {"wbs": LEADS_NODE}},
            {"id": LOOSE, "project_id": LEADS, "title": None, "links": {}, "withheld": True,
             "unlinked": True}],
        "demo_credits": [],
    }
    files["artefacts"] = {**STAMP, "governed_assets": [], "documents": [
        {"id": OUTPUT, "project_id": LEADS, "category": "project-brief", "title": "Brief"}]}
    files["architecture"] = {
        **STAMP, "phase_nodes": [], "waivers": [],
        "artifacts": [{"id": uid(72), "project_id": LEADS, "title": "Map", "document_id": OUTPUT}],
        "contracts": [{"id": CONTRACT, "project_id": LEADS, "title": "Contract",
                       "links": {"node": LEADS_NODE}}],
        "compliance_reviews": [{"id": REVIEW, "project_id": LEADS, "contract_id": CONTRACT,
                                "findings": ["None"]}],
        "board_decisions": [
        {"id": uid(43), "gate": "board", "meta": {"description": "Adopt it"},
         "decisions": [{"id": uid(44), "decision": "approve", "approver_id": uid(48),
                        "approver_name": "non-member"}]}]}
    files["ops"] = {**STAMP, "incidents": []}
    files["work"] = {
        **STAMP,
        "people": [{"id": uid(47), "display_name": "Ada"}],
        "card_types": [{"id": CHORE, "code": "development_chore"}, {"id": CRM, "code": "crm_lead"},
                       {"id": COACH, "code": "coach"}],
        "boards": [{"id": BOARD, "project_id": OPEN, "name": "Board"},
                   {"id": LEADS_BOARD, "project_id": LEADS, "name": "Board"},
                   {"id": SOLO_BOARD, "project_id": SOLO, "name": "Board"}],
        "cards": [dict(SHOWN), dict(HIDDEN),
                  {**SHOWN, "id": uid(3 + 50), "card_type_id": COACH, "name": "Coach: Chore",
                   "interrupted_card_id": CARD},
                  {**SHOWN, "id": uid(54), "board_id": SOLO_BOARD, "name": "Standalone work"},
                  {**SHOWN, "id": PLANNED, "board_id": LEADS_BOARD, "name": "Intake"}],
        "runs": [{"id": RUN, "card_id": LEAD, "project_id": OPEN, "status": "succeeded",
                  "scenario_keys": []}],
        "comments": [{"id": uid(45), "card_id": LEAD, "author_name": None}],
        "approvals": [{"id": uid(46), "gate": "cards.archive", "requested_by": uid(47), "meta": {}},
                      {"id": uid(43), "gate": "board", "meta": {"description": "Adopt it"}}],
    }
    return files


def run(name, want, edit=None, *, wrapper_only=False, after=None):
    data = base / name.replace(" ", "-")
    data.mkdir(parents=True)
    files, wrapped = pack(), pack()
    if edit:
        edit(wrapped)
        if not wrapper_only:
            edit(files)
    for key, value in files.items():
        (data / f"{key}.json").write_text(json.dumps(value))
    (data / "snapshot.js").write_text(
        f"window.CONVEYOR_SNAPSHOT = {json.dumps({**STAMP, **wrapped})};\n")
    if after:
        after(data)
    done = subprocess.run([sys.executable, "-I", check, "--data", str(data)],
                          capture_output=True, text=True)
    said = done.stdout + done.stderr
    if done.returncode != want or "Vastergard" in said:
        print(f"FAIL: PUBPROJ.6 {name}: exit {done.returncode}, expected {want}\n{said}")
        return 1
    print(f"ok: PUBPROJ.6 {name}: exit {want}")
    return 0


def add(section, key, **row):
    return lambda f: f[section].setdefault(key, []).append({"id": uid(99), **row})


def card(**fields):
    return lambda f: f["work"]["cards"].append({**SHOWN, "id": uid(98), "name": SECRET, **fields})


def unstamp(files):
    for value in files.values():
        value.pop("public_projection", None)


def write(name, text):
    def after(data):
        (data / name).parent.mkdir(exist_ok=True)
        (data / name).write_text(text)
    return after


def board_row(**fields):
    return lambda f: f["architecture"]["board_decisions"][0].update(fields)


REFUSED = {
    "a pack from before the rule": unstamp,
    "one row file without the stamp": lambda f: f["ops"].pop("public_projection"),
    "an unlisted type with text": card(card_type_id=CRM),
    "an unknown type with text": card(card_type_id=uid(97)),
    "a card of a customer's board": card(board_id=CLOSED_BOARD),
    "a customer's project": lambda f: f["programme"]["projects"].append(
        {"id": CLOSED, "key": "VASTERGARD", "name": SECRET, "programme_id": None}),
    "a customer's project without text": lambda f: f["programme"]["projects"].append(
        {"id": CLOSED}),
    "a customer's board": add("work", "boards", project_id=CLOSED, name=SECRET),
    "a customer's project marked and kept": lambda f: f["programme"]["projects"].append(
        {"id": uid(95), "key": "VASTERGARD", "programme_id": None, "work_withheld": True}),
    "a CRM project without the mark": lambda f: f["programme"]["projects"][2].pop("work_withheld"),
    "no list of withheld projects": lambda f: f["programme"].pop("withheld_projects"),
    "a project whose meta names a withheld card": lambda f: f["programme"]["projects"][0].update(
        meta={"start_card_id": LEAD}),
    "a hierarchy entry of a customer's project": lambda f: f["msp"]["hierarchy"][
        "projects"].update({CLOSED: {"name": SECRET, "work_packages": []}}),
    "a benefit of a customer's project": add("msp", "benefit_profiles", project_id=CLOSED,
                                             description=SECRET),
    "a requirement of a customer's project": add("architecture", "nonfunctional_requirements",
                                                 project_id=CLOSED, description=SECRET),
    "a dependency on a customer's project": add("msp", "project_dependencies", from_project=OPEN,
                                                to_project=CLOSED, meta={"note": SECRET}),
    "a corrective action that names a withheld card": add("compliance", "capa_actions",
                                                          title=SECRET, evidence=[LEAD]),
    "a proof about a withheld card": add("proofs", "certificates", subject_id=LEAD,
                                         theorem=SECRET),
    "a delivery step that names a withheld run": add("delivery", "units", steps=[
        {"run_id": RUN, "note": SECRET}]),
    "a tranche review that names a customer's project": add("msp", "tranche_reviews",
                                                            evidence={CLOSED: SECRET}),
    "a programme baseline that copies a customer's project": lambda f: f["msp"][
        "programme_baselines"][0]["snapshot"]["projects"].append({"id": CLOSED, "name": SECRET}),
    "a row that names a withheld row": lambda f: f["msp"]["lessons"].extend([
        {"id": uid(94), "statement": None, "withheld": True},
        {"id": uid(93), "statement": SECRET, "meta": {"lesson": uid(94)}}]),
    "a withheld row that kept a field": lambda f: f["msp"]["register_items"][1].update(
        project_key=SECRET),
    "a card beside leads that no plan node names": card(board_id=LEADS_BOARD),
    "a register item beside leads without a link": add("msp", "register_items", project_id=LEADS,
                                                       title=SECRET),
    "a document beside leads that is no registered output": add(
        "artefacts", "documents", project_id=LEADS, category="call-notes", title=SECRET),
    "a baseline beside leads with an unlinked copy": add(
        "msp", "project_baselines", project_id=LEADS,
        snapshot={"wbs": [], "register": [{"id": uid(92), "title": SECRET}]}),
    "a row that names an unlinked row": add("msp", "benefit_measurements", item_id=LOOSE,
                                            method=SECRET),
    "an approval beside leads without a link": add("work", "approvals", gate="board",
                                                   project_id=LEADS, meta={"description": SECRET}),
    "a child of a withheld card": card(parent_card_id=LEAD),
    "a coach card that repeats a withheld title": card(card_type_id=COACH, interrupted_card_id=LEAD),
    "a coach card that names no source": card(card_type_id=COACH),
    "a withheld row with extra text": lambda f: f["work"]["cards"][1].update(spec={"story": SECRET}),
    "a withheld flag that is a string": card(withheld="true"),
    "an archive approval naming a withheld card": lambda f: f["work"]["approvals"][0].update(
        meta={"description": SECRET, "input": {"id": LEAD}}),
    "a card approval that names no card": add("work", "approvals", gate="cards.archive",
                                              meta={"description": SECRET}),
    "a board decision naming a withheld card": board_row(meta={"description": SECRET, "card_id": LEAD}),
    "a board decision whose approval is withheld": lambda f: f["work"]["approvals"][1].update(meta={}),
    "a decision note": board_row(decisions=[{"id": uid(44), "note": SECRET}]),
    "an approver who is not a member": board_row(decisions=[
        {"id": uid(44), "approver_id": uid(48), "approver_name": SECRET}]),
    "a baseline taker who is not a member": lambda f: f["msp"]["project_baselines"][0].update(
        taken_by=uid(48), taken_by_name=SECRET),
    "a comment author who is not a member": add("work", "comments", card_id=CARD,
                                                author_id=uid(48), author_name=SECRET),
    "a plan node of a withheld card": lambda f: f["msp"]["wbs_nodes"][0].update(title=SECRET),
    "a plan node below a withheld one": lambda f: f["msp"]["wbs_nodes"][1].update(body=SECRET),
    "a plan node of a card the pack lacks": add("msp", "wbs_nodes", card_id=uid(96), title=SECRET),
    "a hierarchy entry of a withheld card": lambda f: f["msp"]["hierarchy"]["projects"][OPEN][
        "work_packages"][0].update(title=SECRET),
    "a baseline copy of a withheld node": lambda f: f["msp"]["project_baselines"][0]["snapshot"][
        "wbs"][0].update(title=SECRET),
    "a phase of a withheld node": lambda f: f["architecture"]["phase_nodes"].append(
        {"id": NODE, "title": SECRET}),
    "an incident of a withheld card": lambda f: f["ops"]["incidents"].append(
        {"id": LEAD, "name": SECRET}),
    "a document of a withheld card": add("artefacts", "documents", card_id=LEAD, title=SECRET),
    "a demo credit that cites a withheld card": add("msp", "demo_credits", evidence=[
        {"card_id": LEAD, "text": SECRET}]),
    "a comment author on a withheld card": lambda f: f["work"]["comments"][0].update(
        author_name=SECRET),
    "a run of a withheld card with text": lambda f: f["work"]["runs"][0].update(
        scenario_keys=[SECRET]),
    "a lesson about a withheld card": lambda f: f["msp"]["lessons"][0].update(
        statement=SECRET, meta={"card_id": LEAD}),
    "a lesson whose evidence cites a withheld run": add("msp", "lessons", statement=None, evidence=[
        {"run_id": RUN, "text": SECRET}]),
    "a register item that links a withheld card": add("msp", "register_items", title=SECRET,
                                                      links={"cards": [LEAD]}),
    "a register item of a customer's project": add("msp", "register_items", title=SECRET,
                                                 project_id=CLOSED),
    "a section nobody has checked before": add("config", "next_year", about=LEAD, words=SECRET),
}
fail = run("a filtered pack passes", 0)
for name, edit in REFUSED.items():
    fail |= run(name, 1, edit)
fail |= run("text only in the wrapper", 1, card(card_type_id=CRM), wrapper_only=True)
derived = json.dumps({"packages": [{"key": f"std-{LEAD}", "rule": SECRET}]})
fail |= run("a register that names a withheld card", 1, after=write("rework.json", derived))
fail |= run("a register that names a shown card", 0,
            after=write("rework.json", derived.replace(LEAD, CARD).replace(SECRET, "Chore")))
fail |= run("a note that names a withheld card", 1,
            after=write("conformance.md", f"# Report\n\n{SECRET} is {LEAD}\n"))
fail |= run("a table file", 1, after=write("programme.csv", SECRET))
fail |= run("a file in a subdirectory", 1, after=write("sub/work.json", "{}"))
fail |= run("a file that does not parse", 2, after=write("work.json", "{"))
fail |= run("a derived file that does not parse", 2, after=write("coverage.json", "{"))
fail |= run("a missing file", 2, after=lambda data: (data / "msp.json").unlink())
sys.exit(fail)
PY
}

# PUBPROJ.7 — the real lines of each publish path run with stub commands in place of git, the
# generators and the check. What was published is what the stubs recorded.
publish_paths() {
  python3 - "$ROOT" "$tmp/paths" <<'PY'
import os, re, subprocess, sys, textwrap
from pathlib import Path

root, base = Path(sys.argv[1]), Path(sys.argv[2])
CHECK = "check-public-pack.py"
STUB = """#!/bin/bash
echo "$(basename "$0") $*" >> "$STUB_LOG"
case "$*" in *check-public-pack.py*) exit "$CHECK_RC" ;; esac
case "$(basename "$0") $*" in "git ls-remote"*) printf 'aaaa\\tref\\n' ;; bash*ref.sh*) echo bbbb ;; esac
"""


def workflow_steps(text):
    """The `run: |` blocks of a workflow, in order."""
    found, lines = [], text.splitlines()
    for index, line in enumerate(lines):
        if line.strip() == "run: |":
            depth = len(line) - len(line.lstrip())
            block = []
            for later in lines[index + 1 :]:
                if later.strip() and len(later) - len(later.lstrip()) <= depth:
                    break
                block.append(later)
            found.append(textwrap.dedent("\n".join(block)))
    return found


def between(text, first, last):
    """From the last line starting with `first` before `last`, up to and with `last`."""
    end = text.index(last)
    start = text.rindex(first, 0, end)
    return text[start : text.index("\n", end)]


def published(name, steps, check_rc, goal):
    """Run the steps until one fails, as a job does; True when `goal` was reached."""
    here = base / re.sub(r"\W+", "-", f"{name}-{check_rc}-{len(os.listdir(base))}")
    (here / "bin").mkdir(parents=True)
    (here / "docs/design/scripts").mkdir(parents=True)
    (here / "record").mkdir()
    for file in ("standards.json", "standards.js"):
        (here / "record" / file).write_text('{"generated_at": "now"}')
    stubs = [here / "bin" / one for one in ("git", "python3", "bash", "node", "rsync", "conveyor")]
    for path in [*stubs, here / "docs/design/scripts/publish-standards.sh"]:
        path.write_text(STUB)
        path.chmod(0o755)
    log = here / "log"
    log.touch()
    env = {"PATH": f"{here / 'bin'}:/usr/bin:/bin", "STUB_LOG": str(log), "CHECK_RC": str(check_rc),
           "RUNNER_TEMP": str(here), "GITHUB_TOKEN": "x", "GITHUB_REPOSITORY": "o/r",
           "GITHUB_SHA": "cccc", "conveyor": str(here / "bin/conveyor"), "root": str(here),
           "tmp": str(here), "data": str(here)}
    for step in steps:
        if subprocess.run(["/bin/bash", "-c", step], cwd=here, env=env,
                          capture_output=True).returncode:
            break
    return goal in log.read_text()


def paths(edit):
    publish = edit((root / ".github/workflows/publish-pack.yml").read_text())
    record = edit((root / ".github/workflows/publish-record.yml").read_text())
    data = edit((root / "docs/design/scripts/publish-data.sh").read_text())
    strict = "set -euo pipefail\n"
    assert strict in data[: data.index("data_only")], "publish-data.sh is not strict"
    bundle = between(data, '"$conveyor" snapshot --manifest-only', "# The bundle's own gate")
    install = between(data, '"$conveyor" snapshot --manifest-only', "rsync -a --delete --exclude")
    for name, text in (("publish-pack.yml", publish), ("publish-record.yml", record)):
        assert not re.search(r"continue-on-error|always\(\)|cancelled\(\)|failure\(\)", text), name
    return {
        "publish-pack.yml": (workflow_steps(publish), "git push"),
        "publish-record.yml": (workflow_steps(record), "git push"),
        "publish-data.sh --data-only": ([strict + bundle, "git bundle"], "git bundle"),
        "publish-data.sh": ([strict + install], "rsync"),
    }


def disabled(how):
    """The check's own line, changed; its indentation stays."""
    def edit(text):
        return re.sub(rf"(?m)^( *)(python3 .*{re.escape(CHECK)}.*)$", how, text)
    return edit


base.mkdir()
fail = 0
for name, (steps, goal) in paths(lambda text: text).items():
    if published(name, steps, 1, goal) or published(name, steps, 2, goal):
        print(f"FAIL: PUBPROJ.7 {name} publishes a pack the check refused")
        fail = 1
    elif not published(name, steps, 0, goal):
        print(f"FAIL: PUBPROJ.7 {name}: the harness does not reach the publish")
        fail = 1
    else:
        print(f"ok: PUBPROJ.7 {name} publishes only what the check passed")
for how, change in {
    "commented out": r"\1# \2",
    "with a swallowed exit code": r"\1\2 || true",
    "behind a false condition": r"\1if false; then \2; fi",
}.items():
    for name, (steps, goal) in paths(disabled(change)).items():
        if not published(name, steps, 1, goal):
            print(f"FAIL: PUBPROJ.7 {name}: a check {how} is not noticed")
            fail = 1
if not fail:
    print("ok: PUBPROJ.7 a check that is commented out, swallowed or never reached is noticed")
sys.exit(fail)
PY
}

case "${1:-}" in
  ""|PUBPROJ.5) projected_columns ;;
esac
case "${1:-}" in
  ""|PUBPROJ.6) stored_pack || fail=1 ;;
esac
case "${1:-}" in
  ""|PUBPROJ.7) publish_paths || fail=1 ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "ok: public projection guards"
