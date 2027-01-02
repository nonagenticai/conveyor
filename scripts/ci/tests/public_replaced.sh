#!/usr/bin/env bash
# #4720 — a replaced version is public by its id, status, version and links only.
#
# Usage: bash scripts/ci/tests/public_replaced.sh [REPLACED.<n>]   (without a number: all)
#
# @verify=REPLACED.6  links from an old version keep working, and no page has an empty title
# @verify=REPLACED.10 a pack with text on a replaced row is refused, and nothing is pushed
# @verify=REPLACED.11 the text of a replaced row is not counted as loss
# @verify=REPLACED.12 one vanished replaced row stops the pack
# @verify=REPLACED.13 one lost link or other field of a replaced row stops the pack
# @verify=REPLACED.14 the numbers of newly replaced rows are read before a push
# @verify=REPLACED.15 the limits for rows that are not replaced stay as they are
#
# Hermetic, with the sandbox of pack_publication.sh: a clone with a bare local origin and made-up
# data. The projection is tested in crates/store/tests/snapshot_replaced.rs, the page of a replaced
# version in crates/pack/src/outputs.rs.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/public-replaced.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE PUBLIC_PACK_PRIVATE_NAMES PACK_DATA_REF
python3 -I - "$root" "$tmp" "${1:-}" <<'PY'
import sys
from pathlib import Path

box_source = (Path(sys.argv[1]) / "scripts/ci/tests/pack_publication.sh").read_text()
exec(compile(box_source.split("<<'PY'\n", 1)[1].split("\nSCENARIOS = {", 1)[0], "pack_publication", "exec"))
sys.path.insert(0, str(ROOT / "scripts/ci"))
import public_replaced

TABLES = public_replaced.read_tables(public_replaced.LIST.read_text())
KINDS = [table for table in TABLES if table.status]
FOLLOWS = [table for table in TABLES if table.parent]
DOCUMENT = next(table for table in TABLES if not table.status and not table.parent)
CURRENT = {"architecture_artifact": "approved", "architecture_contract": "live", "governed_asset": "approved",
           "process": "published", "procedure": "published", "prompt": "active"}
TITLE = public_replaced.TITLE
OLD_TEXT = "Tamsin text of an old version"


def uid(table, number, what="a"):
    """A made-up id of letters only, so that no search pattern takes it for a number."""
    digits = "".join("abcdef"[number // 6**place % 6] for place in range(12))
    return f"{'abcdef'[[t.name for t in TABLES].index(table.name) % 6] * 8}-{what * 4}-aaaa-aaaa-{digits}"


def rows_of(content, table):
    return content["data"][f"{table.section}.json"][table.rows]


def page(title, text):
    return (f"<html><head><title>{title} · conveyor</title></head><body><main class=\"doc-body\">{text}"
            "</main></body></html>\n")


def full(table, number):
    row = {field: f"{OLD_TEXT} {field}" for field in table.text}
    row |= {field: uid(table, number, "b") for field in table.keep if field.endswith("_id")}
    row |= {field: 1 for field in ("version", "position") if field in table.keep}
    row["id"] = uid(table, number)
    if table.status:
        row["status"] = CURRENT[table.name]
        row["superseded_by_id"] = None
        row["supersedes_id"] = uid(table, number, "c")
        if "supersedes_id" not in table.keep:
            del row["supersedes_id"]
    else:
        row[table.field] = uid(next(t for t in TABLES if t.name == table.parent), number)
    return row


def sync(content):
    """snapshot.js repeats the sections."""
    sections = {name.removesuffix(".json"): value for name, value in content["data"].items()
                if name.endswith(".json") and name != "manifest.json"}
    content["data"]["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n"
    return content


def versions(rows, **more):
    """A pack with this many current rows of every kind, with the rows and the page that go with them."""
    content = pack(**more)
    for table in KINDS + FOLLOWS:
        rows_of(content, table).extend(full(table, number) for number in range(rows))
    index = []
    for number in range(rows):
        artefact, document = rows_of(content, KINDS[0])[number], uid(DOCUMENT, number, "d")
        artefact["document_id"] = document
        rows_of(content, DOCUMENT).append({"id": document, "title": OLD_TEXT, "kind": "markdown"})
        content["data"]["register.json"]["unassigned"].append({"id": document, "title": OLD_TEXT})
        content["docs"][f"output-{document}.html"] = page(OLD_TEXT, f"<p>{OLD_TEXT}</p>")
        index.append({"id": document, "title": OLD_TEXT})
        content["data"]["work.json"]["cards"].append({
            "id": uid(DOCUMENT, number, "e"), "name": "An outage", "card_type_id": "type-1", "unit_key": "U-a"})
        content["data"]["ops.json"]["incidents"].append({
            "id": uid(DOCUMENT, number, "e"), "runbook_procedure_id": uid(table_of("procedure"), number),
            "runbook_key": OLD_TEXT, "runbook_title": OLD_TEXT,
            "postmortem_asset_id": uid(table_of("governed_asset"), number), "postmortem_title": OLD_TEXT})
    return listed(content, index)


def listed(content, index):
    content["docs"]["outputs.js"] = f"window.CONVEYOR_OUTPUTS = {json.dumps({'outputs': index})};\n"
    return sync(content)


def replace(content, numbers, names=None):
    """What the exporter makes of these rows when newer versions replaced them."""
    content = copy.deepcopy(content)
    for table in KINDS + FOLLOWS:
        if names and (table.parent or table.name) not in names:
            continue
        for place, row in enumerate(rows_of(content, table)):
            if row["id"] not in {uid(table, number) for number in numbers}:
                continue
            row = public_replaced.strip(table, row)
            if table.status:
                row.update(status=table.status, superseded_by_id=uid(table, 99))
            rows_of(content, table)[place] = row
    replaced = public_replaced.replaced_ids(TABLES, {
        name.removesuffix(".json"): value for name, value in content["data"].items() if name.endswith(".json")})
    index = json.loads(content["docs"]["outputs.js"].split(" = ", 1)[1].rstrip(";\n"))["outputs"]
    for place, row in enumerate(rows_of(content, DOCUMENT)):
        if row["id"] in replaced["document"]:
            rows_of(content, DOCUMENT)[place] = {
                **public_replaced.strip(DOCUMENT, row), "replaced": True, "superseded_by_id": None}
            content["docs"][f"output-{row['id']}.html"] = page(
                TITLE, f"<h1>{TITLE}</h1><p>This version was replaced, so its text is not shown. "
                       "There is no current version.</p>")
    for row in content["data"]["register.json"]["unassigned"] + index:
        if row["id"] in replaced["document"]:
            row["title"] = TITLE
    for row in content["data"]["ops.json"]["incidents"]:
        if row["runbook_procedure_id"] in replaced["procedure"]:
            row.update(runbook_key=None, runbook_title=None)
        if row["postmortem_asset_id"] in replaced["governed_asset"]:
            row["postmortem_title"] = None
    return listed(content, index)


def start(box, content):
    """Make this the published pack and the accepted reference."""
    commit = box.publish(content)
    box.main({}, reference=commit)
    return content


def quiet(result):
    assert OLD_TEXT not in result[1] and "aaaa-aaaa" not in result[1], f"the output has a value: {result[1]}"
    return result


def table_of(name):
    return next(table for table in TABLES if table.name == name)


def change(content, table, number, edit):
    """A copy of the pack in which `edit` changed one row."""
    new = copy.deepcopy(content)
    edit(next(row for row in rows_of(new, table) if row["id"] == uid(table, number)))
    return sync(new)


def drop(content, table, number):
    new = copy.deepcopy(content)
    rows = rows_of(new, table)
    rows[:] = [row for row in rows if row["id"] != uid(table, number)]
    return sync(new)


NONE = "lost 0 value(s) in 0 kind(s)"


def text_is_no_loss(box):
    before = start(box, versions(25))
    after = replace(before, range(22))
    result = quiet(box.check(after))
    passed(result, f"against published: {NONE}", f"against reference: {NONE}",
           "against published: 0 loss(es) of replaced rows")
    for table in KINDS:
        assert f" {table.name}=22 " in result[1], result[1]
    passed(box.push(after), "push-pack-data: pushed")
    # Without the status the same lost text is a loss, row by row.
    for table in KINDS:
        undone = copy.deepcopy(after)
        for number in range(22):
            next(r for r in rows_of(undone, table) if r["id"] == uid(table, number))["status"] = CURRENT[table.name]
        stopped(quiet(box.check(sync(undone))), "22 " + f"{table.section}.json.{table.rows}[].", "STOP the loss reaches")
    # A row that got another id is another row.
    other = change(after, KINDS[0], 1, lambda row: row.update(id=uid(KINDS[0], 77)))
    stopped(quiet(box.check(other)), "STOP the loss reaches")


def vanished(box):
    before = start(box, replace(versions(4), range(3)))
    for table in KINDS:
        gone = drop(before, table, 1)
        stopped(quiet(box.check(gone)), f"  1 replaced {table.name}\n", "STOP a replaced row vanished")
    gone = drop(before, KINDS[0], 1)
    box.main({EXPECTED: f"{ids_sum(uid(KINDS[0], 2))} | replaced {KINDS[0].name} | 1 | retired\n"})
    stopped(box.check(gone), "STOP a replaced row vanished")
    box.main({EXPECTED: f"{ids_sum(uid(KINDS[0], 1))} | replaced {KINDS[0].name} | 1 | retired\n"})
    passed(box.check(gone), "1 more expected")
    page_gone = copy.deepcopy(before)
    del page_gone["docs"][f"output-{uid(DOCUMENT, 1, 'd')}.html"]
    stopped(quiet(box.check(page_gone)), "  1 replaced page\n", "STOP a replaced row vanished")
    # Of a row that is not replaced, one that vanished is counted with the other values.
    stopped(quiet(box.check(drop(before, KINDS[0], 3))), "STOP the loss reaches")


def lost_link(box):
    before = start(box, replace(versions(4), range(3)))
    for table in KINDS:
        link = "supersedes_id" if "supersedes_id" in table.keep else "superseded_by_id"
        for field, edit in ((link, lambda row, link=link: row.pop(link)),
                            ("version", lambda row: row.update(version=None))):
            lost = change(before, table, 1, edit)
            stopped(quiet(box.check(lost)), f"  1 replaced {table.name}.{field}\n", "STOP a replaced row vanished")
    # The same for a row that was replaced since the last pack.
    fresh = replace(before, range(4))
    passed(box.check(fresh))
    for field in ("project_id", "contract_id"):
        lost = change(fresh, KINDS[0], 3, lambda row, field=field: row.update({field: None}))
        stopped(quiet(box.check(lost)), f"  1 replaced {KINDS[0].name}.{field}\n")
    other = change(fresh, KINDS[0], 3, lambda row: row.update(supersedes_id=uid(KINDS[0], 88)))
    stopped(quiet(box.check(other)), f"  1 replaced {KINDS[0].name}.supersedes_id\n")


def read_before_push(box):
    before = start(box, replace(versions(6), range(2)))
    after = replace(replace(before, range(2, 5), ("process",)), [5], ("procedure",))
    line = "architecture_artifact=0 architecture_contract=0 governed_asset=0 process=3 procedure=1 prompt=0"
    passed(quiet(box.check(after)), f"Newly-Replaced: {line} bundle=")
    passed(box.check(before), "process=0 procedure=0 prompt=0")
    # A push waits until a person gives back the line of exactly this bundle.
    commit = box.commit(after)
    first = box.push(commit, read=False)
    stopped(quiet(first), line, "nothing was pushed", "push-pack-data.sh")
    assert box.staged() == ""
    shown = re.search(r"(?m)^  (Newly-Replaced: .*)$", first[1])[1]
    env = {"PUBLIC_PACK_NAMES_FILE": str(box.names)}
    # Another export with the same numbers needs its own reading.
    later = copy.deepcopy(after)
    later["data"]["manifest.json"]["generated_at"] = "2026-01-02T00:00:00Z"
    of_another = re.search(r"(?m)^  (Newly-Replaced: .*)$", box.push(later, read=False)[1])[1]
    assert line in of_another and of_another != shown
    for answer in ("", "yes", "Newly-Replaced:", shown.rsplit(" ", 1)[0], shown.replace("process=3", "process=2"),
                   of_another):
        result = sh("bash", PUSH, commit, answer, cwd=box.dir, ok=False, env=env)
        stopped(result, "nothing was pushed")
        assert box.staged() == "", answer
    passed(sh("bash", PUSH, commit, shown, cwd=box.dir, ok=False, env=env), "push-pack-data: pushed")
    message = sh("git", "-C", str(box.origin), "show", "-s", "--format=%B", box.staged())[1]
    assert shown in message.splitlines(), message


def other_limits_stay(box):
    before = start(box, replace(versions(8), range(3)))
    for table in KINDS:
        field = sorted(set(table.text) - {"kind"})[0]
        for number, verdict in ((4, passed), (5, stopped)):
            new = copy.deepcopy(before)
            for place in range(3, 3 + number):
                next(row for row in rows_of(new, table) if row["id"] == uid(table, place)).pop(field)
            verdict(quiet(box.check(sync(new))), f"  {number} {table.section}.json.{table.rows}[].{field}\n")


def text_is_refused(box):
    good = start(box, replace(versions(4), range(3)))

    def command(content):
        folder = box.home / "pack"
        shutil.rmtree(folder, ignore_errors=True)
        for half, files in content.items():
            (folder / half).mkdir(parents=True)
            for name, value in files.items():
                (folder / half / name).write_text(value if isinstance(value, str) else json.dumps(value))
        return quiet(sh("python3", "-I", str(ROOT / "scripts/ci/check-public-replaced.py"), "--pack",
                        str(folder / "data"), ok=False))

    passed(command(good), "ok   the files", "ok   snapshot.js", "ok   the pages: 3 of a replaced version")
    bad = {}
    for table in KINDS + FOLLOWS:
        field = sorted(table.text)[0]
        bad[f"text on a replaced {table.name}"] = change(
            good, table, 1, lambda row, field=field: row.update({field: OLD_TEXT}))
    titled = copy.deepcopy(good)
    next(r for r in rows_of(titled, DOCUMENT) if r["id"] == uid(DOCUMENT, 1, "d"))["title"] = OLD_TEXT
    bad["text on a replaced document"] = sync(titled)
    incident = copy.deepcopy(good)
    incident["data"]["ops.json"]["incidents"][1]["runbook_key"] = OLD_TEXT
    bad["an incident with the title of a replaced procedure"] = sync(incident)
    register_title = copy.deepcopy(good)
    register_title["data"]["register.json"]["unassigned"][1]["title"] = OLD_TEXT
    bad["the title of a replaced version in the register"] = sync(register_title)
    old_page = copy.deepcopy(good)
    old_page["docs"][f"output-{uid(DOCUMENT, 1, 'd')}.html"] = page(OLD_TEXT, f"<p>{OLD_TEXT}</p>")
    bad["a page with text of a replaced version"] = old_page
    for finding, content in bad.items():
        stopped(command(content), f"{finding} x1")
        stopped(quiet(box.push(content)), finding, "does not follow the rule (replaced)")
        assert box.staged() == "", finding
    for name in ("architecture.json", "snapshot.js"):
        broken = copy.deepcopy(good)
        broken["data"][name] = '{"artifacts": ['
        stopped(command(broken), f"FAIL {name}: cannot be read")
        stopped(box.push(broken), "nothing was pushed")
        assert box.staged() == ""
    passed(box.push(good), "push-pack-data: pushed")


def chain(box):
    """Three versions, each with a page, and a link, a review and an approval of an old one."""
    artefacts, contracts = table_of("architecture_artifact"), table_of("architecture_contract")
    content = versions(3)
    project = {"id": uid(artefacts, 0, "b"), "programme_id": "programme-a", "key": "EXAMPLE", "name": "Example",
               "status": "active", "meta": {}}
    data = content["data"]
    data["programme.json"] = {"projects": [project], "programme": [{"id": "programme-a", "key": "P", "name": "P"}]}
    data["msp.json"]["tranches"] = [{"id": "tranche-a", "number": 1, "status": "authorised"}]
    for table in (artefacts, contracts):
        rows = rows_of(content, table)
        for number, row in enumerate(rows):
            row["project_id"] = project["id"]
            row["supersedes_id"] = rows[number - 1]["id"] if number else None
    data["architecture.json"]["links"] = [{"id": uid(artefacts, 0, "e"), "kind": "realises",
                                           "from_artifact_id": uid(artefacts, 0), "to_artifact_id": uid(artefacts, 2)}]
    data["architecture.json"]["compliance_reviews"] = [
        {"id": uid(contracts, 0, "e"), "contract_id": uid(contracts, 0), "project_id": project["id"]}]
    data["work.json"]["approvals"] = [{"id": uid(contracts, 0, "b"), "project_id": project["id"], "gate": "board",
                                       "status": "approved", "meta": {"subject_id": uid(contracts, 0)}}]
    new = replace(sync(content), range(2))
    for table in KINDS:
        for number in range(2):
            next(r for r in rows_of(new, table) if r["id"] == uid(table, number))["superseded_by_id"] = uid(
                table, number + 1)
    return content, sync(new)


def links_work(box):
    before, after = chain(box)
    for table in (table_of("architecture_artifact"), table_of("architecture_contract")):
        by_id = {row["id"]: row for row in rows_of(after, table)}
        row = by_id[uid(table, 0)]
        for _ in range(2):
            row = by_id[row["superseded_by_id"]]
        assert row["status"] == CURRENT[table.name] and row["title"], "the oldest version leads to the current one"
        named = {row["supersedes_id"] for row in by_id.values() if row["supersedes_id"]}
        assert named <= set(by_id), "a version names a row that is not in the pack"
    architecture = after["data"]["architecture.json"]
    ids = {row["id"] for key in ("artifacts", "contracts") for row in architecture[key]}
    linked = [architecture["links"][0][f"{end}_artifact_id"] for end in ("from", "to")]
    assert {*linked, architecture["compliance_reviews"][0]["contract_id"],
            after["data"]["work.json"]["approvals"][0]["meta"]["subject_id"]} <= ids
    for name, content in (("before", before), ("after", after)):
        folder = box.home / name
        for half, files in content.items():
            (folder / half).mkdir(parents=True)
            for file, value in files.items():
                (folder / half / file).write_text(value if isinstance(value, str) else json.dumps(value))
        pages = folder / "pages"
        passed(sh("python3", "-I", str(ROOT / "scripts/generate-standards.py"), "--snapshot", str(folder / "data"),
                  "--outputs-dir", str(folder / "docs"), "--findings-out", str(folder / "findings.json"),
                  "--data-out", str(folder / "record"), "--html-out", str(pages), ok=False))
        passed(sh("python3", "-I", str(ROOT / "scripts/build-programme-progress.py"), "--snapshot",
                  str(folder / "data"), "--outputs-dir", str(folder / "docs"), "--out", str(folder / "progress.md"),
                  ok=False))
        built = {path.name: path.read_text() for path in pages.glob("*.html")}
        assert built, "no page was built"
        for file, text in built.items():
            assert not re.search(r"<(title|h1|h2|li)>\s*(</|<span)", text), f"{name}: an empty title in {file}"
        if name == "after":
            assert any(TITLE in text for text in built.values()), "no page names a replaced version"
            assert not re.search(r"\d+ [,);]", (folder / "progress.md").read_text()), "a count without a name"


def carry(box):
    """The build takes the text from a decision that was replaced since the snapshot, in a pack with the rule."""
    script = (ROOT / "docs/design/scripts/publish-standards.sh").read_text()
    code = script.split("python3 - \"$root\" \"$snapshot\" <<'PY'\n", 1)[1].split("\nPY\n", 1)[0]
    gone = THIRD.replace("Status: Accepted", "Status: Superseded")
    asset = table_of("governed_asset")
    for ruled in (True, False):
        content = pack(rule=RULE if ruled else None)
        sections = {"artefacts": copy.deepcopy(content["data"]["artefacts.json"])}
        content["data"]["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n"
        home = box.home / f"carry-{ruled}"
        shutil.copytree(box.dir, home, ignore=shutil.ignore_patterns(".git"))
        for half, files in content.items():
            (home / "docs/design" / half).mkdir(parents=True)
            for name, value in files.items():
                (home / "docs/design" / half / name).write_text(value if isinstance(value, str) else json.dumps(value))
        (home / DECISION).write_text(gone)
        (home / "docs/decisions/0003-old.md").write_text(gone.replace("0001", "0003"))
        sh("python3", "-I", "-c", code, str(home), str(home / "docs/design/data"))
        built = json.loads((home / "docs/design/data/artefacts.json").read_text())["governed_assets"]
        script_half = (home / "docs/design/data/snapshot.js").read_text().split(" = ", 1)[1].rstrip(";\n")
        assert json.loads(script_half)["artefacts"]["governed_assets"] == built, "the two copies differ"
        assert built[0]["status"] == "superseded"
        if not ruled:
            assert len(built) == 2 and built[0]["title"] == "A better choice"
            continue
        assert len(built) == 1, "the build adds no row for a decision that was replaced before"
        assert set(built[0]) <= asset.keep, built[0]
        # The pack that the build makes of this bundle is the published form of the bundle.
        box.main({DECISION: gone})
        bundle, live = stamped(box, content), copy.deepcopy(content)
        live["data"]["artefacts.json"]["governed_assets"] = built
        live["data"]["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {script_half};\n"
        live["data"]["manifest.json"] = json.loads(box.git("show", f"{bundle}:docs/design/data/manifest.json"))
        box.publish(live)
        passed(box.check(bundle), "already published", "there is nothing new to scan")
        box.main({DECISION: SECOND})
        result = box.check(bundle)
        assert "already published" in result[1], "main has every version of its source"


SCENARIOS = {6: (links_work, carry), 10: (text_is_refused,), 11: (text_is_no_loss,), 12: (vanished,),
             13: (lost_link,), 14: (read_before_push,), 15: (other_limits_stay,)}
chosen = [number for number in SCENARIOS if ONLY in ("", f"REPLACED.{number}")]
if not chosen:
    sys.exit(f"public_replaced: unknown scenario {ONLY!r}")
failed = 0
for number in chosen:
    for case in SCENARIOS[number]:
        try:
            case(Box(f"r{number}-{case.__name__}"))
            print(f"ok: REPLACED.{number} {case.__name__}", flush=True)
        except Exception as error:  # the other cases still run
            failed += 1
            print(f"FAIL: REPLACED.{number} {case.__name__}: {type(error).__name__}: {error}", file=sys.stderr, flush=True)
sys.exit(1 if failed else 0)
PY
