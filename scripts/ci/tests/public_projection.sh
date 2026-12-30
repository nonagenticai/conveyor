#!/usr/bin/env bash
# The public projection's reviewed-column guard (#4599).
#
# @verify=PUBPROJ.5 the committed projection passes, and a source that publishes a new free-text
#                   column, a new JSON key or a whole table row is refused by name
# @verify=PUBPROJ.6 a stored pack is refused when it has no rule stamp, shows a card of an unlisted
#                   type or outside the programme, or cannot be read; a filtered pack passes
# @verify=PUBPROJ.7 both publish paths run that check on the files before anything is committed,
#                   and they fail when it fails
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
refuses "a new meta key" \
  "c.meta ->> 'plan' AS plan," "c.meta ->> 'plan' AS plan, c.meta ->> 'email' AS email," \
  '`cards`: column `email` is not reviewed'
refuses "a new JSON key" \
  "'axis_b', e.axis_b, 'value', e.value," "'axis_b', e.axis_b, 'value', e.value, 'notes', e.notes," \
  '`architecture_artifacts`: column `notes` is not reviewed'
refuses "a whole table row" \
  'SELECT id, code, label, definition, is_active, version' 'SELECT *' \
  '`card_types`: whole-row publication'
}
}

# PUBPROJ.6 — one filtered pack, then one defect at a time. Names are invented.
stored_pack() {
  python3 - "$ROOT/scripts/ci/check-public-pack.py" "$tmp/packs" <<'PY'
import copy, json, subprocess, sys
from pathlib import Path

check, base = sys.argv[1], Path(sys.argv[2])
STAMP = {"public_projection": "public-projection/v1"}
PLAIN = ["organisation", "config", "artefacts", "architecture", "compliance", "ops", "measure",
         "delivery", "proofs", "secrets"]
SHOWN = {"id": "c1", "board_id": "b1", "card_type_id": "t1", "parent_card_id": None, "name": "Chore"}
HIDDEN = {"id": "c2", "board_id": "b1", "list_id": "l1", "card_type_id": None,
          "parent_card_id": None, "archived_at": None, "name": None, "task_lists": [],
          "withheld": True}


def pack():
    files = {name: dict(STAMP) for name in PLAIN}
    files["programme"] = {**STAMP, "projects": [{"id": "p1", "programme_id": "g1"},
                                                {"id": "p2", "programme_id": None}]}
    files["msp"] = {**STAMP, "lessons": [{"id": "s1", "statement": None, "meta": {}}]}
    files["work"] = {
        **STAMP,
        "card_types": [{"id": "t1", "code": "development_chore"}, {"id": "t2", "code": "crm_lead"}],
        "boards": [{"id": "b1", "project_id": "p1"}, {"id": "b2", "project_id": "p2"}],
        "cards": [dict(SHOWN), dict(HIDDEN)],
        "runs": [],
        "approvals": [{"id": "a1", "gate": "cards.archive", "meta": {}}],
    }
    return files


def run(name, files, want, *, wrapper=None, after=None):
    data = base / name.replace(" ", "-")
    data.mkdir(parents=True)
    for key, value in files.items():
        (data / f"{key}.json").write_text(json.dumps(value))
    wrapped = wrapper or {**STAMP, **{key: files[key] for key in ("work", "programme", "msp")}}
    (data / "snapshot.js").write_text(f"window.CONVEYOR_SNAPSHOT = {json.dumps(wrapped)};\n")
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


def changed(edit):
    files = pack()
    edit(files)
    return files


def card(**fields):
    return lambda files: files["work"]["cards"].append({**SHOWN, "id": "c9", **fields})


secret = "Quillon Vastergard"
old = {key: {k: v for k, v in value.items() if k != "public_projection"}
       for key, value in pack().items()}
bad_wrapper = {**STAMP, **copy.deepcopy(changed(card(card_type_id="t2", name=secret)))}
fail = 0
fail |= run("a filtered pack passes", pack(), 0)
fail |= run("a pack from before the rule", old, 1)
fail |= run("one row file without the stamp", changed(lambda f: f["ops"].pop("public_projection")), 1)
fail |= run("an unlisted type with text", changed(card(card_type_id="t2", name=secret)), 1)
fail |= run("an unknown type with text", changed(card(card_type_id="t3", name=secret)), 1)
fail |= run("a card outside the programme", changed(card(board_id="b2", name=secret)), 1)
fail |= run("a child of a withheld card", changed(card(parent_card_id="c2", name=secret)), 1)
fail |= run("text only in snapshot.js", pack(), 1, wrapper=bad_wrapper)
fail |= run("a withheld row with extra text",
            changed(lambda f: f["work"]["cards"][1].update(spec={"story": secret})), 1)
fail |= run("an archive approval naming a withheld card", changed(
    lambda f: f["work"]["approvals"][0].update(meta={"description": secret, "input": {"id": "c2"}})), 1)
fail |= run("a lesson about a withheld card", changed(
    lambda f: f["msp"]["lessons"][0].update(statement=secret, meta={"card_id": "c2"})), 1)
fail |= run("a file that does not parse", pack(), 2,
            after=lambda data: (data / "work.json").write_text("{"))
fail |= run("a derived file that does not parse", pack(), 2,
            after=lambda data: (data / "coverage.json").write_text("{"))
fail |= run("a missing file", pack(), 2, after=lambda data: (data / "msp.json").unlink())
sys.exit(fail)
PY
}

# PUBPROJ.7 — the check sits between the generator and the commit, on a line of its own under
# `set -e`, so its exit code stops the publish.
publish_paths() {
  python3 - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
CASES = {
    ".github/workflows/design-pack-publish.yml": (
        "bash scripts/ci/design-pack.sh --data",
        "python3 -I scripts/ci/check-public-pack.py --data docs/design/data",
        "commit=$(bash scripts/ci/build-design-pack-ref.sh",
    ),
    "docs/design/scripts/publish-data.sh": (
        'if [ "$data_only" = 1 ]; then',
        'python3 -I "$root/scripts/ci/check-public-pack.py" --data "$tmp/data"',
        'bundle="${BUNDLE_DIR:-',
    ),
}


def guarded(text, before, check, after):
    lines = [line.strip() for line in text.splitlines()]
    try:
        first = next(i for i, line in enumerate(lines) if line.endswith(before))
        last = next(i for i, line in enumerate(lines) if i > first and line.startswith(after))
    except StopIteration:
        return False
    strict = any(line == "set -euo pipefail" for line in lines[:first])
    return strict and check in lines[first:last]


fail = 0
for name, (before, check, after) in CASES.items():
    text = (root / name).read_text(encoding="utf-8")
    if not guarded(text, before, check, after):
        print(f"FAIL: PUBPROJ.7 {name} does not check the pack before it is committed")
        fail = 1
    elif guarded(text.replace(check, f"{check} || true"), before, check, after):
        print(f"FAIL: PUBPROJ.7 {name}: a swallowed exit code is not noticed")
        fail = 1
    else:
        print(f"ok: PUBPROJ.7 {name} checks the pack before it is committed")
# The full publish installs its files with rsync; the check must follow the last rewrite of them.
text = (root / "docs/design/scripts/publish-data.sh").read_text(encoding="utf-8")
head = text[: text.index('rsync -a --delete --exclude')]
if CASES["docs/design/scripts/publish-data.sh"][1] not in head[head.rindex("--manifest-only"):]:
    print("FAIL: PUBPROJ.7 the full publish installs files the check did not read")
    fail = 1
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
