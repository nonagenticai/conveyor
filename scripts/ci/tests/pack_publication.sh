#!/usr/bin/env bash
# #4737 — a new public pack is compared with the last one before it is published.
#
# Usage: bash scripts/ci/tests/pack_publication.sh [PACKGUARD.<n>]   (without a number: all)
#
# Hermetic: a sandbox clone with a bare local origin, made-up data, no network and no database.
# PACKGUARD.11 and .19 are Rust tests: apps/server/src/publish.rs and
# crates/api/tests/publish_action.rs.
#
# PACKGUARD.22 also proves that one reader, one pattern file and one file with cases exist.
#
# @verify=PACKGUARD.1  @verify=PACKGUARD.2  @verify=PACKGUARD.3  @verify=PACKGUARD.4
# @verify=PACKGUARD.5  @verify=PACKGUARD.6  @verify=PACKGUARD.7  @verify=PACKGUARD.8
# @verify=PACKGUARD.9  @verify=PACKGUARD.10 @verify=PACKGUARD.12 @verify=PACKGUARD.13
# @verify=PACKGUARD.14 @verify=PACKGUARD.15 @verify=PACKGUARD.16 @verify=PACKGUARD.17
# @verify=PACKGUARD.18 @verify=PACKGUARD.20 @verify=PACKGUARD.21 @verify=PACKGUARD.22
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/pack-publication.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
# A caller's git and pack environment must not reach the sandbox.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE PUBLIC_PACK_PRIVATE_NAMES PACK_DATA_REF
python3 -I - "$root" "$tmp" "${1:-}" <<'PY'
import ast
import copy
import gzip
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import uuid
from collections import Counter
from pathlib import Path

ROOT, TMP, ONLY = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), sys.argv[3]
CHECK = "scripts/ci/check-pack-publication.py"
TEXT, PATTERNS = "scripts/ci/public_text.py", "scripts/ci/public-text-patterns.json"
CASES = "scripts/fixtures/public-text.json"
SEED = "scripts/seed-adr-register.py"
WORKFLOWS = (".github/workflows/publish-pack.yml", ".github/workflows/publish-record.yml")
PUSH = "docs/design/scripts/push-pack-data.sh"
# The push step reads a bundle back with these (#4720); the lists are data of the exporter.
READ_BACK = ("scripts/ci/check-public-cards.py", "scripts/ci/check-public-approval-meta.py",
             "scripts/ci/check-public-replaced.py", "scripts/ci/public_pack.py", "scripts/ci/public_replaced.py",
             "crates/store/src/public_card_types.txt", "crates/store/src/public_approval_meta.txt",
             "crates/store/src/public_replaced.txt")
REVIEWED = "crates/store/src/public_reviewed_cards.txt"
EXPECTED = "scripts/ci/pack-publication-expected.txt"
HARMLESS = "scripts/ci/pack-publication-harmless.txt"
VERDICTS = "docs/evidence/pack-publication-verdicts.json"
REFERENCE = "docs/evidence/pack-publication-reference.json"
LIVE, STAGED = "refs/heads/design-pack-live", "refs/heads/design-pack-data"
RULE = {"id": "card-origin", "version": 1}
NAME = "Quillon Verbeke"
SALT = "# salt: " + "5a" * 32
TRIAL = " | trial: 2026-01-31 " + "0" * 64
ENV = {
    **{k: v for k, v in os.environ.items() if not k.startswith("GIT_")},
    "GIT_CONFIG_GLOBAL": "/dev/null",
    "GIT_CONFIG_SYSTEM": "/dev/null",
    **{f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER")
       for what, value in (("NAME", "fixture"), ("EMAIL", "fixture@example.invalid"))},
}


def sh(*args, cwd=None, stdin=None, ok=True, env=None):
    done = subprocess.run(args, cwd=cwd, input=stdin, capture_output=True, env={**ENV, **(env or {})})
    out = (done.stdout + done.stderr).decode()
    if ok:
        assert done.returncode == 0, f"{args[:4]} failed: {out}"
    return done.returncode, out


# Two versions of one decision record: the bundle has the row of the first, main has the second.
DECISION = "docs/decisions/0001-a-choice.md"
FIRST = "# 0001 — A choice\n\nStatus: Proposed · Date: 2026-01-01\n\nA text.\n"
SECOND = "# 0001 — A better choice\n\nStatus: Accepted · Date: 2026-01-02\n\nA text.\n"
THIRD = SECOND.replace("2026-01-02", "2026-01-03")
STAMP = "2026-01-01T00:00:00Z"
spec = importlib.util.spec_from_file_location("seed_adr_register", ROOT / SEED)
register = sys.modules[spec.name] = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(register)


def from_source(text, path=DECISION):
    """The title, status and meta that the build makes of a decision record."""
    with tempfile.TemporaryDirectory(dir=TMP) as home:
        file = Path(home) / path
        file.parent.mkdir(parents=True)
        file.write_text(text)
        row = register.parse_adr(file, Path(home))
    return {"title": row.title, "status": row.status, "meta": row.meta}


def renew(live):
    """What the build does with an ADR row whose source in this repository changed."""
    live["data"]["artefacts.json"]["governed_assets"][0].update(
        from_source(SECOND), updated_at=STAMP)


def new_decisions(box, live):
    """Two new decision records on main, and the rows that the build adds for them."""
    for number in (2, 3):
        path, key = f"docs/decisions/000{number}-more.md", f"adr-000{number}"
        text = f"# 000{number} — Choice {number}\n\nStatus: Accepted · Date: 2026-01-02\n\nA text.\n"
        box.main({path: text})
        live["data"]["artefacts.json"]["governed_assets"].append({
            "id": str(uuid.uuid5(uuid.NAMESPACE_URL, f"conveyor:carry:{key}")), "key": key, "kind": "adr",
            "created_at": STAMP, "updated_at": STAMP, "version": 1, **from_source(text, path)})


def pack(rows=40, rule=RULE):
    """A made-up pack: data files by name, and pages."""
    cards = [{"id": f"card-{n}", "name": f"Work item {n}", "note": f"Note {n}", "card_type_id": "type-1",
              "unit_key": f"U-{n}"} for n in range(rows)]
    files = {
        "work.json": {"card_text_rule": "card-text/v1", "card_types": [{"id": "type-1", "code": "development_chore"}],
                      "cards": cards, "runs": [{"id": f"run-{n}", "state": f"done {n}"} for n in range(rows)],
                      "run_steps": [], "approvals": [], "approval_decisions": [], "people": []},
        "programme.json": {"projects": []},
        "architecture.json": {"artifacts": [], "contracts": [], "board": [], "board_decisions": []},
        "config.json": {"processes": [], "process_steps": [], "procedures": [], "prompts": [], "prompt_sections": []},
        "msp.json": {"wbs_nodes": [], "demo_credits": [], "tranche_reviews": []},
        "ops.json": {"incidents": []},
        "register.json": {"projects": [], "unassigned": []},
        "artefacts.json": {"documents": [{"id": "doc-1", "title": "A plan"}],
                           "generated_at": STAMP,
                           "governed_assets": [{"id": "asset-1", "key": "adr-0001", "kind": "adr",
                                                "updated_at": "2026-01-01T09:00:00.123+00:00", **from_source(FIRST)}]},
    }
    manifest = {"schema": "design-snapshot/v1", "generated_at": "2026-01-01T00:00:00Z", "files": []}
    if rule:
        manifest["publication_rule"] = rule
    # The copy of the sections for the pages. It is always this one, so a text that a test adds to a
    # file is found once.
    sections = {name.removesuffix(".json"): content for name, content in files.items()}
    files["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n"
    files["manifest.json"] = manifest
    return {"data": files, "docs": {
        "output-one.html": "<p>Page one</p>\n", "output-two.html": "<p>Page two</p>\n",
        "outputs.js": 'window.CONVEYOR_OUTPUTS = {"outputs": []};\n'}}


class Box:
    """A clone of a repository that has the scripts, and its local origin."""

    def __init__(self, name):
        self.home, self.dir, self.origin = TMP / name, TMP / name / "clone", TMP / name / "origin.git"
        self.home.mkdir()
        sh("git", "init", "-q", "--bare", "-b", "main", str(self.origin))
        sh("git", "clone", "-q", str(self.origin), str(self.dir))
        self.git("config", "core.hooksPath", str(self.home / "no-hooks"))
        for path in (CHECK, TEXT, PATTERNS, PUSH, "docs/design/scripts/publish-data.sh", ".githooks/pre-push", SEED,
                     *READ_BACK):
            (self.dir / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / path, self.dir / path)
        (self.dir / REVIEWED).write_text("# none\n")
        self.names = self.home / "names.txt"
        self.name_list(NAME)
        self.report = self.home / "report.txt"
        self.published = self.publish(pack())
        # The field names of these packs, as the source of the export has them.
        self.main({DECISION: FIRST, "crates/fixture.rs": "// work json cards runs id name note remark state rows text a b c d e\n"})
        self.main({DECISION: SECOND, EXPECTED: "# none\n", HARMLESS: "# none\n", VERDICTS: '{"verdicts": []}\n'},
                  reference=self.published)

    def git(self, *args, ok=True, **more):
        return sh("git", "-C", str(self.dir), *args, ok=ok, **more)[1].strip()

    def name_list(self, *names):
        self.names.write_text("\n".join((SALT, *names)) + "\n")

    def commit(self, content, message="bundle", parent=None):
        """A commit with exactly this pack; text and bytes are written as they are."""
        index = {"GIT_INDEX_FILE": str(self.home / "index")}
        Path(index["GIT_INDEX_FILE"]).unlink(missing_ok=True)
        lines = ""
        for half, files in content.items():
            for name, value in files.items():
                raw = value if isinstance(value, bytes) else (
                    value if isinstance(value, str) else json.dumps(value, indent=1)).encode()
                blob = self.git("hash-object", "-w", "--stdin", stdin=raw)
                lines += f"100644 {blob}\tdocs/design/{half}/{name}\n"
        self.git("update-index", "--add", "--index-info", stdin=lines.encode(), env=index)
        tree = self.git("write-tree", env=index)
        return self.git("commit-tree", tree, *(("-p", parent) if parent else ()), "-m", message)

    def publish(self, content):
        commit = content if isinstance(content, str) else self.commit(content, "live")
        tag = f"refs/tags/design-pack-data-at/{commit}"
        self.git("push", "-q", "-f", "origin", f"{commit}:{LIVE}", f"{commit}:{tag}")
        return commit

    def main(self, files, reference=None):
        if reference:
            raw = subprocess.run(
                ["git", "-C", str(self.dir), "show", f"{reference}:docs/design/data/manifest.json"],
                capture_output=True, check=True, env=ENV).stdout
            tag = f"refs/tags/design-pack-data-at/{reference}"
            files = {**files, REFERENCE: json.dumps({
                "commit": reference, "manifest_sha256": hashlib.sha256(raw).hexdigest(), "ref": tag})}
        self.write(files)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "main")
        self.git("push", "-q", "origin", "HEAD:refs/heads/main")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def write(self, files):
        for path, text in files.items():
            (self.dir / path).parent.mkdir(parents=True, exist_ok=True)
            (self.dir / path).write_text(text)

    def check(self, content, *args, names=True, env=None):
        new = content if isinstance(content, str) else self.commit(content)
        extra = ("--names", str(self.names)) if names else ()
        return sh("python3", "-I", CHECK, "--new", new, *extra, "--private-report", str(self.report),
                  *args, cwd=self.dir, ok=False, env=env)

    def push(self, content, read=True):
        """Run the push step; with `read`, also as the person who read the numbers that it shows."""
        new = content if isinstance(content, str) else self.commit(content)
        env = {"PUBLIC_PACK_NAMES_FILE": str(self.names)}
        code, out = sh("bash", PUSH, new, cwd=self.dir, ok=False, env=env)
        shown = re.search(r"(?m)^  (Newly-Replaced: .*)$", out)
        if not read or not shown:
            return code, out
        assert code == 1, "the push did not wait for somebody to read the numbers"
        return sh("bash", PUSH, new, shown[1], cwd=self.dir, ok=False, env=env)

    def staged(self):
        return sh("git", "-C", str(self.origin), "rev-parse", "--verify", "--quiet", STAGED, ok=False)[1].strip()


def passed(result, *parts):
    assert result[0] == 0, result[1]
    for part in parts:
        assert part in result[1], f"{part!r} is not in: {result[1]}"


def stopped(result, *parts):
    assert result[0] == 1, f"it did not stop (exit {result[0]}): {result[1]}"
    assert "Traceback" not in result[1], result[1]
    for part in parts:
        assert part in result[1], f"{part!r} is not in: {result[1]}"


def refresh(content):
    """Keep snapshot.js equal to the JSON files of this bundle, as the build writes it."""
    files = content["data"]
    if isinstance(files.get("snapshot.js"), str):
        sections = {name.removesuffix(".json"): value for name, value in files.items()
                    if name not in ("manifest.json", "snapshot.js") and isinstance(value, dict)}
        files["snapshot.js"] = f"window.CONVEYOR_SNAPSHOT = {json.dumps(sections)};\n"
    return content


def without(number, field="name", mark=None, base=None):
    """The pack with this field of the first cards gone or marked."""
    new = copy.deepcopy(base or pack())
    for card in new["data"]["work.json"]["cards"][:number]:
        card.pop(field) if mark is None else card.update({field: mark})
    return refresh(new)


def lose(base, name, number):
    new = copy.deepcopy(base)
    for card in new["data"]["work.json"]["cards"][:number]:
        card.pop(name, None)
    return refresh(new)


def with_text(text, page=False):
    new = pack()
    if page:
        new["docs"]["output-one.html"] += f"<p>{text}</p>\n"
    else:
        new["data"]["work.json"]["cards"][3]["remark"] = text
    return refresh(new)


def manifest_sum(content):
    return hashlib.sha256(json.dumps(content["data"]["manifest.json"], indent=1).encode()).hexdigest()


def ids_sum(*ids):
    return hashlib.sha256("".join(f"{i}\n" for i in sorted(ids)).encode()).hexdigest()


def loss_limits(box):
    passed(box.check(without(4)), "lost 4 value(s) in 1 kind(s)", "4 work.json.cards[].name")
    for mark in (None, "withheld", "", "placeholder"):
        result = box.check(without(5, mark=mark))
        stopped(result, "5 work.json.cards[].name", "STOP the loss reaches")
        assert "Work item" not in result[1] and "card-" not in result[1], result[1]
    spread = pack()
    for file in ("a", "b", "c", "d", "e"):
        spread["data"][f"{file}.json"] = {"rows": [{"id": f"{file}{n}", "text": f"{file} {n}"} for n in range(4)]}
    box.publish(spread)
    fewer = copy.deepcopy(spread)
    for file in ("a", "b", "c", "d"):
        for row in fewer["data"][f"{file}.json"]["rows"]:
            row.pop("text")
    passed(box.check(fewer), "lost 16 value(s) in 4 kind(s)")
    for row in fewer["data"]["e.json"]["rows"]:
        row.pop("text")
    stopped(box.check(fewer), "lost 20 value(s) in 5 kind(s)")
    page = pack()
    del page["docs"]["output-two.html"]
    box.publish(pack())
    passed(box.check(page), "1 page")


def expected_withdrawals(box):
    gone = [f"card-{n}" for n in range(6)]
    line = f"{ids_sum(*gone)} | work.json.cards[].name | 6 | test data\n"
    new = without(6)
    box.write({EXPECTED: line})
    stopped(box.check(new), "STOP the loss reaches")
    box.main({EXPECTED: line})
    passed(box.check(new), "6 more expected")
    other = pack()
    for card in other["data"]["work.json"]["cards"][1:7]:
        card.pop("name")
    refresh(other)
    stopped(box.check(other), "STOP the loss reaches")
    stopped(box.check(without(7)), "7 work.json.cards[].name")
    box.main({EXPECTED: line.replace("test data", "card-1 and others")})
    stopped(box.check(new), "STOP not compared")


def cannot_compare(box):
    good, empty = pack(), {"data": {"manifest.json": {}}, "docs": {}}
    broken = pack()
    broken["data"]["work.json"] = '{"cards": ['
    for new in (broken, empty):
        stopped(box.check(new), "STOP not compared")
    stopped(box.check(good, "--published", "refs/heads/none"), "STOP not compared")
    box.publish(empty)
    stopped(box.check(good), "STOP not compared")
    box.publish(box.published)
    passed(box.check(good))
    entry = json.loads((box.dir / REFERENCE).read_text())
    for change in ({"manifest_sha256": "0" * 64}, {"commit": "0" * 40}, {"ref": LIVE}, {"ref": None}):
        box.main({REFERENCE: json.dumps({**entry, **change})})
        stopped(box.check(good), "STOP not compared")
    box.git("rm", "-q", REFERENCE)
    box.main({})
    stopped(box.check(good), "STOP not compared")


# `.alt` is never a registered domain (RFC 9476); the search leaves example.com out.
HITS = {
    "e-mail address": "write to someone@company.alt",
    "telephone number": "call +31 6 12 34 56 78 today",
    "token": "use ghp_" + "a1B2" * 9,
    "connection address": "postgres://reader:x@db/main",
    "private name": f"asked by {NAME}",
}


def hits_stop(box):
    for kind, text in HITS.items():
        for page in (False, True):
            result = box.push(with_text(text, page))
            stopped(result, f"hit(s): {kind}", "nothing was pushed")
            for secret in (text.split()[-1], "card-3", "output-one"):
                assert secret not in result[1], f"{kind}: the output repeats {secret!r}"
            assert box.staged() == "", f"{kind}: something was pushed"
            private = Path(re.search(r"not for sharing: (\S+)", result[1])[1])
            assert box.dir not in private.parents and private.stat().st_mode & 0o077 == 0
            assert ("output-one.html" if page else "| card-3 |") in private.read_text()
            shutil.rmtree(private.parent)
    result = box.check(pack(), "--private-report", str(box.dir / "report.txt"))
    stopped(result, "outside the work tree")


def spelling(box):
    for text in (NAME.upper(), NAME.replace(" ", "   "), NAME.replace(" ", "\n")):
        stopped(box.check(with_text(f"for {text}.")), "hit(s): private name")
    passed(box.check(with_text(f"the {NAME}nburg street")))


def no_name_list(box):
    for names in (None, "", "# only a comment\n", f"{NAME}\n", b"\xff\xfe"):
        box.names.unlink(missing_ok=True)
        if names is not None:
            box.names.write_bytes(names if isinstance(names, bytes) else names.encode())
        stopped(box.check(with_text("a new text")), "STOP names not checked")
        stopped(box.push(with_text("a new text")), "nothing was pushed")
        assert box.staged() == ""


def harmless(box):
    new = with_text(HITS["connection address"])
    line = f"{manifest_sum(new)} | connection address | 1 | sample value\n"
    box.write({HARMLESS: line})
    stopped(box.check(new), "1 hit(s): connection address")
    box.main({HARMLESS: line})
    passed(box.check(new), "reviewed as no private data")
    more = copy.deepcopy(new)
    more["data"]["work.json"]["cards"][4]["remark"] = "postgres://other:x@db/main"
    refresh(more)
    stopped(box.check(more), "2 hit(s): connection address")
    other = copy.deepcopy(new)
    other["data"]["manifest.json"]["generated_at"] = "2026-01-02T00:00:00Z"
    stopped(box.check(other), "1 hit(s): connection address")
    box.main({HARMLESS: line.replace("sample value", HITS["connection address"])})
    stopped(box.check(new), "STOP not compared")


def not_covered(box):
    passed(box.check(with_text("a new text")),
           "covers one stored pack and no other part of the public projection")


def only_checked_content(box):
    good = box.commit(with_text("a new text"))
    passed(box.push(good), "push-pack-data: pushed")
    first = box.staged()
    tree = box.git("rev-parse", first + "^{tree}")
    assert re.search(rf"^Pack-Check: v1 tree={tree} manifest=[0-9a-f]{{64}} .* names=checked$",
                     box.git("show", "-s", "--format=%B", first), re.M)
    assert box.git("show", f"{first}:docs/design/data/work.json") == box.git(
        "show", f"{good}:docs/design/data/work.json")
    changed = with_text(HITS["e-mail address"])
    message = box.git("show", "-s", "--format=%B", first)
    stopped(box.push(box.commit(changed, message)), "hit(s): e-mail address")
    stopped(box.check(box.commit(changed, message), names=False), "names not checked")
    assert box.staged() == first
    passed(box.push(with_text("another text")))
    assert box.git("rev-parse", box.staged() + "^") == first, "the push is no fast-forward"


def direct_push(box):
    marker = box.home / "shared-hook-stdin"
    shared = box.dir / ".git/hooks/pre-push"
    shared.parent.mkdir(exist_ok=True)
    shared.write_text(f'#!/bin/sh\ncat >"{marker}"\n')
    shared.chmod(0o755)
    box.git("config", "core.hooksPath", str(box.dir / ".githooks"))
    bare = box.commit(pack())
    forged = box.commit(pack(), f"x\n\nPack-Check: v1 tree={'0' * 40} manifest=0 names=checked")
    unread = box.commit(pack())
    tree = box.git("rev-parse", unread + "^{tree}")
    unread = box.commit(pack(), f"x\n\nPack-Check: v1 tree={tree} manifest=0 names=checked")
    for commit in (bare, forged, unread):
        for branch in (STAGED, "refs/heads/some-lane"):
            code, out = sh("git", "push", "origin", f"{commit}:{branch}", cwd=box.dir, ok=False)
            assert code != 0 and PUSH in out, out
    assert box.staged() == "" and not marker.exists()
    box.write({"README.md": "text\n", "docs/design/data/actions.json": "[]\n"})
    box.git("add", "-A")
    box.git("commit", "-q", "-m", "no pack data")
    box.git("push", "-q", "origin", "HEAD:refs/heads/lane")
    assert "refs/heads/lane" in marker.read_text(), "the shared hook did not get the pushed refs"
    box.git("push", "-q", "origin", ":refs/heads/lane")
    passed(box.push(with_text("a new text")))


def rule_required(box):
    for rule in (None, {"id": "card-origin"}, {"id": "other", "version": 1}, {"id": "card-origin", "version": True}):
        new = with_text("a new text")
        new["data"]["manifest.json"].pop("publication_rule")
        if rule:
            new["data"]["manifest.json"]["publication_rule"] = rule
        commit = box.commit(new)
        stopped(box.push(commit), "does not name the publication rule", "nothing was pushed")
        stopped(box.check(commit), "does not name the publication rule")
    assert box.staged() == ""
    passed(box.push(with_text("a new text")))
    old = pack(rule=None)
    box.publish(old)
    passed(box.check(old, names=False), "already published")
    merge_run(box)


CONVEYOR = '''#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
args = sys.argv[1:]
value = lambda name: Path(args[args.index(name) + 1])
if "--manifest-only" not in args:
    pack = json.loads(Path(os.environ["FIXTURE_PACK"]).read_text())
    for half, target in (("data", value("--out")), ("docs", value("--outputs-dir"))):
        for name, content in pack[half].items():
            (target / name).write_text(content if isinstance(content, str) else json.dumps(content, indent=1))
'''


def every_mode(box):
    stub = box.home / "conveyor"
    stub.write_text(CONVEYOR)
    stub.chmod(0o755)
    home = box.home / "homepage"
    (home / "design").mkdir(parents=True)
    source = box.home / "pack.json"
    source.write_text(json.dumps(with_text(HITS["e-mail address"])))
    # The publish derives the rework register before the check. Here its rules fail, so the register
    # says "not calculated"; test_rework_register.py and design_pack_data.sh prove the rest.
    shutil.copy2(ROOT / "scripts/rework_register.py", box.dir / "scripts/rework_register.py")
    (box.dir / "scripts/derive_rework_register.py").write_text("raise SystemExit('no rules here')\n")
    bundle, before = box.home / "bundle", box.git("status", "--porcelain", "--ignored")
    env = {"CONVEYOR_BIN": str(stub), "FIXTURE_PACK": str(source), "HOMEPAGE": str(home),
           "BUNDLE_DIR": str(bundle), "PUBLIC_PACK_NAMES_FILE": str(box.names),
           "CONVEYOR_LIVE_SSH_HOST": "", "CONVEYOR_LIVE_SSH_KEY": ""}
    for mode in ((), ("--data-only",)):
        result = sh("bash", "docs/design/scripts/publish-data.sh", *mode, cwd=box.dir, ok=False, env=env)
        stopped(result, "hit(s): e-mail address", "nothing was written")
        assert not bundle.exists() and not list((home / "design").iterdir()), mode
        assert box.git("status", "--porcelain", "--ignored") == before, mode
    text = (box.dir / "docs/design/scripts/publish-data.sh").read_text()
    assert not re.search(r"git [^\n]*push", text), "the bundle script has a push command"
    assert PUSH in text


def step_blocks(path):
    """The steps of a workflow: (name, text)."""
    parts = re.split(r"(?m)^      - ", (ROOT / path).read_text().split("    steps:\n", 1)[1])
    return ["      - " + part for part in parts[1:]]


def second_look_order(steps):
    """The index of the check step, which must stand before every write."""
    looks = [n for n, step in enumerate(steps) if "python3 -I " + CHECK in step]
    writes = [n for n, step in enumerate(steps) if re.search(r"git push|install-design-pack-data", step)]
    assert writes, "the workflow has no write step"
    assert len(looks) == 1 and looks[0] < min(writes), "no check step before the write"
    for n in writes:
        if "PACK_DATA_REF" in steps[n] or "install-design-pack-data" in steps[n]:
            assert "steps.bundle.outputs.commit" in steps[n], "the write does not use the checked commit"
    return looks[0]


def main_only(text):
    """A publish job starts for main only, in the environment that holds the list."""
    triggers = text.split("\non:\n", 1)[1].split("\nconcurrency:", 1)[0]
    events = set(re.findall(r"(?m)^  ([a-z_]+):", triggers))
    assert events <= {"push", "schedule", "workflow_dispatch"}, f"another trigger: {events}"
    assert re.search(r"(?m)^    branches: \[main\]$", triggers), "a push to another branch starts it"
    jobs = re.findall(r"(?m)^  [a-z-]+:\n", text.split("\njobs:\n", 1)[1])
    assert len(jobs) == 1, "another job can write"
    condition = re.search(r"(?m)^    if: (.*)$", text)
    wanted = "${{ !github.event.repository.private && github.ref == 'refs/heads/main' }}"
    assert condition and condition[1] == wanted, "the job is not limited to main"
    assert re.search(r"(?m)^    environment: design-pack-publish$", text), "no environment"


def second_look(box):
    unrecorded = with_text("a new text")
    box.git("push", "-q", "origin", f"{box.commit(unrecorded)}:{STAGED}")
    output = box.home / "output"
    env = {"PACK_CHECK_REF": STAGED, "GITHUB_OUTPUT": str(output)}
    listed = {**env, "PUBLIC_PACK_PRIVATE_NAMES": box.names.read_text()}
    scripts = []

    def look(script, env):
        output.unlink(missing_ok=True)
        return sh("bash", "-c", script, cwd=box.dir, ok=False, env=env)

    def refused(script):
        """No list, an empty one and one that cannot be used: never a pass, never a crash."""
        for names in (None, "", "\n", "# only a comment\n", f"{NAME}\n", f"{SALT}\nTamsin\n"):
            secret = {} if names is None else {"PUBLIC_PACK_PRIVATE_NAMES": names}
            result = look(script, {**env, **secret})
            stopped(result, "STOP names not checked, the list cannot be used: ")
            assert not re.search("quillon|verbeke|tamsin", result[1], re.I), result[1]
            assert not output.exists(), "a stopped check names a commit"
        stopped(look(script, env), "the list cannot be used: it is missing or empty")

    for path in WORKFLOWS:
        text = (ROOT / path).read_text()
        main_only(text)
        assert "fetch-depth: 0" in text, f"{path}: no earlier versions of the decision records"
        for bad in (text.replace(" && github.ref == 'refs/heads/main'", ""),
                    text.replace("branches: [main]", "branches: [main, 'issue/**']"),
                    text.replace("\n  workflow_dispatch:", "\n  pull_request:\n  workflow_dispatch:"),
                    text.replace("    environment: design-pack-publish\n", "")):
            assert bad != text
            try:
                main_only(bad)
            except AssertionError:
                continue
            raise AssertionError(f"{path}: a wider start is not noticed")
        steps = step_blocks(path)
        at = second_look_order(steps)
        for bad in (steps[:at] + steps[at + 1 :], steps[:at] + steps[at + 1 :] + [steps[at]]):
            try:
                second_look_order(bad)
            except AssertionError:
                continue
            raise AssertionError(f"{path}: a missing or late check step is not noticed")
        assert "continue-on-error" not in text and "always()" not in text, path
        script = re.sub(r"(?m)^ {10}", "", steps[at].split("        run: |\n", 1)[1])
        scripts.append(script)
        refused(script)
    box.git("push", "-q", "origin", f":{STAGED}")
    passed(box.push(unrecorded))
    for script in scripts:
        refused(script)  # the record of the push step does not replace the list
        passed(look(script, listed))
        assert output.read_text() == f"commit={box.staged()}\n"


PUSHES = {
    WORKFLOWS[0]: ["refs/heads/design-pack-live", "refs/tags/design-pack-data-at/${GITHUB_SHA}"],
    WORKFLOWS[1]: ["refs/heads/record-live"],
}


def push_targets(text):
    """The refs that a workflow pushes to, each in the form <commit>:<ref>."""
    joined = re.sub(r"\\\n\s*", " ", text)
    joined = re.sub(r"(?m)^\s*#.*$", "", joined)
    pins = dict(re.findall(r'(?m)^\s*(\w+)="(refs/[^"]+)"$', joined))
    pushes = re.findall(r"git push ([^\n;]*)", joined)
    targets = [re.search(r'"\$commit:([^"]+)"', push) for push in pushes]
    assert pushes and all(targets), "a push without a plain target"
    return [pins.get(t[1].removeprefix("$"), t[1]) for t in targets]


def merge_run(box):
    """A run after a merge: the published bundle again, or a stop. Such a run gives no input.

    The stored bundle has a name of the list, as a bundle from before the list can have.
    """
    output = box.home / "output"
    env = {"PACK_CHECK_REF": STAGED, "GITHUB_OUTPUT": str(output)}
    listed = {**env, "PUBLIC_PACK_PRIVATE_NAMES": box.names.read_text()}
    scripts = []

    def look(script, env):
        output.unlink(missing_ok=True)
        result = sh("bash", "-c", script, cwd=box.dir, ok=False, env=env)
        assert NAME.lower() not in result[1].lower(), "the log shows a name"
        assert not re.search(r"\bline \d|\bentr(y|ies)\b|\d+ name", result[1]), result[1]
        return result

    for path, wanted in PUSHES.items():
        text = (ROOT / path).read_text()
        assert push_targets(text) == wanted, f"{path} pushes to {push_targets(text)}"
        steps = step_blocks(path)
        step = steps[second_look_order(steps)]
        assert STAGED in step, f"{path} does not check the stored bundle"
        scripts.append(re.sub(r"(?m)^ {10}", "", step.split("        run: |\n", 1)[1]))
    bundle = pack(rule=None)  # like the packs of today
    bundle["data"]["work.json"]["cards"][1]["note"] = f"Written with {NAME}"
    bundle["data"]["snapshot.js"] = script_file(bundle)
    bundle["data"]["rework.json"] = {"packages": [{"key": "v1-rule:1", "title": "A rework"}]}
    commit = box.commit(bundle)
    box.git("push", "-q", "-f", "origin", f"{commit}:{STAGED}")
    live = copy.deepcopy(bundle)
    renew(live)
    live["data"]["snapshot.js"] = script_file(live, rework=live["data"]["rework.json"])
    live["data"]["coverage.json"] = {"made": "from source"}
    box.publish(live)
    box.main({DECISION: THIRD})  # main has a newer text than the published pack
    before = sh("git", "-C", str(box.origin), "for-each-ref")
    for script in scripts:
        for secret in (env, listed):
            result = look(script, secret)
            passed(result, "there is nothing new to scan",
                   f"pack-publication: manifest_sha256 {manifest_sum(bundle)}",
                   f"pack-publication: published manifest_sha256 {manifest_sum(bundle)}")
            assert output.read_text() == f"commit={commit}\n"
    # Any other bundle: a changed value, a new row, a new file, a changed page, another export, a
    # changed asset. Each still has the name, also when it names the rule and the list.
    for change in ("value", "row", "file", "page", "register", "manifest", "asset", "asset text", "hand-made asset",
                   "asset time", "asset meta", "new asset"):
        new = copy.deepcopy(bundle)
        cards = new["data"]["work.json"]["cards"]
        assets = new["data"]["artefacts.json"]["governed_assets"]
        if change == "value":
            cards[0]["note"] = "another note"
        elif change == "row":
            cards.append({"id": "card-new", "name": "Another item"})
        elif change == "file":
            new["data"]["more.json"] = {"rows": []}
        elif change == "page":
            new["docs"]["output-one.html"] = "<p>Another page</p>\n"
        elif change == "register":
            new["data"]["rework.json"] = {"packages": []}
        elif change == "manifest":
            new["data"]["manifest.json"]["generated_at"] = "2026-01-02T00:00:00Z"
        elif change == "asset":
            assets[0]["owner"] = "somebody"
        elif change == "asset text":
            assets[0].update(title="Another choice", meta={"content_sha256": "2" * 64})
        elif change == "hand-made asset":  # the checksum of main's newest text, and another text
            assets[0].update(from_source(THIRD), title="Another choice")
        elif change == "asset time":
            assets[0]["updated_at"] = "another text"
        elif change == "asset meta":
            assets[0]["meta"]["amends"] = ["another text"]
        else:
            assets.append({"id": "asset-2", "key": "adr-0002", "kind": "adr", "title": "New"})
        ruled = copy.deepcopy(new)
        ruled["data"]["manifest.json"]["publication_rule"] = RULE
        for number, reason in ((box.commit(new), "STOP the manifest does not name the publication rule"),
                                (stamped(box, ruled), "STOP 1 hit(s): private name")):
            box.git("push", "-q", "-f", "origin", f"{number}:{STAGED}")
            for script in scripts:
                stopped(look(script, listed), reason)
                assert not output.exists(), f"{change}: a stopped check names a commit"
                stopped(look(script, env), "the list cannot be used")
    box.git("push", "-q", "-f", "origin", f"{commit}:{STAGED}")
    assert sh("git", "-C", str(box.origin), "for-each-ref") == before, "the check changed a ref"


SECTIONS = {"work", "programme", "architecture", "config", "msp", "ops", "register"}


def script_file(content, **more):
    """The copy of the data in a script; it has the time of the bundle once, at the top."""
    half = dict(content["data"]["artefacts.json"])
    others = {name: value for name, value in content["data"].items()
              if name.removesuffix(".json") in SECTIONS and name.endswith(".json")}
    others = {name.removesuffix(".json"): value for name, value in others.items()}
    script = {"schema": 1, "generated_at": half.pop("generated_at"), "artefacts": half, **others, **more}
    return "window.PACK = " + json.dumps(script) + ";\n"


def nothing_new(box):
    bundle = pack(rule=None)
    bundle["data"]["snapshot.js"] = script_file(bundle)
    bundle["data"]["rework.json"] = {"packages": [{"key": "v1-rule:1", "title": "A rework"}]}
    live = copy.deepcopy(bundle)
    live["data"]["coverage.json"] = {"made": "from source, with a new text"}
    renew(live)
    live["data"]["snapshot.js"] = script_file(live, rework=live["data"]["rework.json"])
    live["docs"]["standards.html"] = "<p>rendered from source</p>\n"
    box.publish(live)
    passed(box.check(bundle, names=False), "nothing new to scan")
    for register in ({"packages": []}, None):  # a register with other content, and none
        new = copy.deepcopy(bundle)
        new["data"]["rework.json"] = register
        if register is None:
            del new["data"]["rework.json"]
        result = box.check(new, names=False)
        stopped(result, "names not checked")
        assert "already published" not in result[1]
    for change in ("artefacts.json", "work.json"):
        new = copy.deepcopy(bundle)
        key = "documents" if change == "artefacts.json" else "cards"
        new["data"][change][key][0]["title"] = "another text"
        stopped(box.check(new, names=False), "names not checked")


def new_decisions_stay_green(box):
    """Two new decision records on main, and then an ordinary run."""
    bundle = pack(rule=None)
    bundle["data"]["snapshot.js"] = script_file(bundle)
    live = copy.deepcopy(bundle)
    renew(live)
    new_decisions(box, live)
    live["data"]["snapshot.js"] = script_file(live)
    box.publish(live)
    passed(box.check(bundle, names=False), "already published", "nothing new to scan")
    fresh = with_text("a new text")  # a new bundle did not lose the rows either
    fresh["data"]["snapshot.js"] = script_file(fresh)
    passed(box.check(fresh), "against published: lost 0 value(s)")
    short = without(8, base=bundle)  # published after a verdict; the reference is an older pack
    short["data"]["snapshot.js"] = script_file(short)
    box.publish(short)
    passed(box.check(short, names=False), "against reference: lost 8 value(s)", "already published")


def listed(content):
    """The manifest with an entry for every file, as the export writes it."""
    new = copy.deepcopy(content)
    rows = []
    for half, start in (("data", ""), ("docs", "../docs/")):
        for name, value in new[half].items():
            if name != "manifest.json":
                raw = (value if isinstance(value, str) else json.dumps(value, indent=1)).encode()
                rows.append({"bytes": len(raw), "path": start + name, "records": 3,
                             "sha256": hashlib.sha256(raw).hexdigest()})
    new["data"]["manifest.json"]["files"] = rows
    return new


def nothing_rides_along(box):
    """Every part of a bundle that can reach a pack is compared with the published one."""
    base = pack()
    base["data"]["snapshot.js"] = script_file(base)
    live = copy.deepcopy(base)
    live["data"]["conformance.json"] = {"rows": []}  # carried by the build, not by the bundle
    live["data"]["standards.json"] = {"made": "from source"}
    box.publish(stamped(box, listed(live)))
    good = listed(base)
    passed(box.check(stamped(box, good), names=False), "already published", "nothing new to scan")

    def entry(**change):
        new = copy.deepcopy(good)
        new["data"]["manifest.json"]["files"][0].update(change)
        return new

    def file(name, text, half="data"):
        new = copy.deepcopy(base)
        new[half][name] = text
        return listed(new)

    other = copy.deepcopy(good)
    other["data"]["manifest.json"]["files"].append(
        {"bytes": 1, "path": f"{NAME}.json", "records": 1, "sha256": "0" * 64})
    twice = json.dumps(base["data"]["artefacts.json"], indent=1).replace(
        '"documents"', f'"documents": "{NAME}", "documents"', 1)
    for what, new in (("conformance.json", file("conformance.json", {"rows": [NAME]})),
                      ("conformance.md", file("conformance.md", f"by {NAME}\n")),
                      ("an entry with more", entry(note=NAME)),
                      ("an entry with another number", entry(records=NAME)),
                      ("an entry without a file", other),
                      ("a page that nobody lists", file("notes.html", f"<p>{NAME}</p>", "docs")),
                      ("a repeated key", file("artefacts.json", twice)),
                      ("the start of a script", file("snapshot.js", f"/* {NAME} */ " + script_file(base))),
                      ("another register in the script", file("snapshot.js", script_file(base, rework=[NAME])))):
        commit = stamped(box, new)
        result = box.check(commit)
        stopped(result)
        assert "already published" not in result[1], what
        if what != "a repeated key":  # that one is not even read
            assert "hit(s): private name" in result[1], f"{what}: {result[1]}"
            stopped(box.check(commit, names=False), "names not checked")


def register_counts(box):
    """The values of the rework register are counted like all the others, and its text is scanned."""
    def package(n):
        """A package with the fields of a real one: 76 values, and a `key` in place of an `id`."""
        facts = ("acceptance_command", "apply_to", "artefact", "disposition", "feature", "kind", "owner_project",
                 "rule", "scope", "severity", "spec", "standard", "subject_count", "title")
        subjects = [f"subject {n}"]
        return {"key": f"v1-rule:{n}", "status": "open", **{fact: f"{fact} {n}" for fact in facts},
                "baseline": {"disposition": "open", "earliest_expires": "2026-06-01", "entries": 1, "owners": ["a"]},
                "definition_of_done": [{"evidence": "a", "met": False, "scenario": f"{s}"} for s in range(2)],
                "definition_of_ready": [{"criterion": f"{c}", "evidence": "a", "met": True} for c in range(6)],
                "dod": [{"evidence": "a", "item": f"{i}", "met": False} for i in range(2)],
                "evidence": [{"file": f"{n}.md", "rule": "a", "source": "b", "subjects": subjects}],
                "scenarios": [{"given": ["a"], "key": f"{s}", "name": "b", "then": ["c"], "when": ["d", "e"]}
                              for s in range(2)],
                "story": {"action": "a", "benefit": "b", "persona": "c"},
                "subjects": [{"detail": "a", "disposition": "b", "expires": "2026-06-01", "owner": "a",
                              "reason": "b", "severity": "c", "subject": subjects[0]}]}

    packages = [package(n) for n in range(298)]
    title = "rework.json.packages[].title"
    limit = "STOP the loss reaches"
    # The source has the field names of a package, so the output may show them.
    words = sorted({word for place in leaf_values(packages[0]) for word in re.findall(r"\w+", place)})
    box.main({"crates/register.rs": f"// packages {' '.join(words)}\n"})
    box.publish(stamped(box, with_register(pack(), packages)))
    # Emptied or gone: with other changes, equal apart from this, and under the list of the last check.
    for change in (with_text("a new text"), pack()):
        stopped(box.check(with_register(change, [], reason="not calculated")), f"298 {title}", limit)
    emptied = with_register(pack(), [])
    stopped(box.check(stamped(box, emptied)), f"298 {title}", limit)
    stopped(box.push(emptied), f"298 {title}", limit, "nothing was pushed")
    gone = pack()
    gone["data"]["snapshot.js"] = script_file(gone)
    stopped(box.check(stamped(box, gone)), f"298 {title}", limit)
    # As many packages, but other ones.
    other = [package(n + 5) for n in range(298)]
    stopped(box.check(with_register(pack(), other)), f"5 {title}", limit)
    # A normal update: another order, a new package, and another title, status and piece of evidence.
    update = [package(298), *reversed(copy.deepcopy(packages))]
    update[1].update(title="A better title", status="ready")
    update[2]["evidence"].append({"file": "more.md"})
    updated = with_register(pack(), update)
    passed(box.check(updated), "against published: lost 0 value(s)")
    # One finished package that leaves has more values than the limit, so it needs the list on main.
    values = sum(1 for _ in leaf_values(packages[0]))
    shorter = with_register(pack(), packages[1:])
    result = box.check(shorter)
    stopped(result, f"against published: lost {values} value(s)", f"1 {title}", limit)
    assert values == 76, values
    assert "v1-rule" not in result[1], "the output shows a row"
    row = ids_sum(packages[0]["key"])
    assert f"lost | published | {title} | {packages[0]['key']}" in box.report.read_text()
    counts = Counter(f"rework.json.packages[]{place}" for place in leaf_values(packages[0]))
    box.main({EXPECTED: "".join(f"{row} | {kind} | {number} | retired\n" for kind, number in counts.items())})
    passed(box.check(shorter), f"{values} more expected")
    stopped(box.check(with_register(pack(), packages[:-1])), f"1 {title}", limit)  # another package
    passed(box.push(updated), "push-pack-data: pushed")
    for name in ("rework.json", "rework.js"):
        bad = with_register(pack(), packages)
        bad["data"][name] = {"packages": packages, "reason": NAME} if name == "rework.json" else f"window.R = '{NAME}';"
        if name == "rework.json":
            refresh(bad)
        stopped(box.check(bad), "hit(s): private name")
    # Another register is another bundle, so it needs the rule, the scan and the list of names.
    result = box.check(stamped(box, updated), names=False)
    stopped(result, "names not checked")
    assert "already published" not in result[1]
    stopped(box.check(with_register(pack(rule=None), update)), "the manifest does not name the publication rule")


def emptied_pages(box):
    """A page without visible text is lost; a page that is much shorter is only reported."""
    def page(text):
        return (f"<html><head><title>A page</title></head><body><header>The site</header><main>{text}</main>"
                "<footer>The end</footer></body></html>\n")

    def with_pages(number, text):
        new = pack()
        new["docs"] = {f"output-{n}.html": page(text if n < number else f"<p>{'word ' * 40}{n}</p>") for n in range(8)}
        return new

    box.publish(with_pages(0, ""))
    for empty in ("", " \n", "<p>&nbsp;</p>", "<p>&#8203;</p>", "<!-- a text --><script>let a = 1;</script>",
                  '<div hidden><p>a word</p></div>', '<div hidden="hidden"><p>a word</p></div>',
                  '<div style="display:none"><p>a word</p></div>',
                  '<div style="display: none !important; color: red"><p>a word</p></div>',
                  '<span style="visibility:hidden">a word</span>',
                  '<span aria-hidden="true">a word</span>',
                  '<div hidden><div>a <b>word</b></div>tail</div>',
                  "<details><p>a word</p></details>",
                  "<details><summary hidden>s</summary><p>a word</p></details>",
                  "<dialog><p>a word</p></dialog>",
                  "<noscript><p>a word</p></noscript>",
                  "<iframe><p>a word</p></iframe>",
                  "<template><p>a word</p></template>",
                  '<div style="display&#58;none"><p>a word</p></div>',
                  '<div style="DISPLAY&#58;NONE; color:red"><p>a word</p></div>',
                  '<div style="display&#58;none&#59; color:red"><p>a word</p></div>'):
        stopped(box.check(with_pages(5, empty)), "lost 5 value(s) in 1 kind(s)", "5 page", "STOP the loss reaches")
    passed(box.check(with_pages(4, '<span aria-hidden="false">a word</span>')),
           "against published: lost 0 value(s)")  # an aria-hidden value that is not true stays visible
    for open_form in ("<details open><summary>s</summary><p>a word</p></details>",
                      "<dialog open><p>a word</p></dialog>"):
        passed(box.check(with_pages(5, open_form)), "against published: lost 0 value(s)")
    # A closed details keeps its first summary visible and hides the rest of its content.
    passed(box.check(with_pages(5, "<details><summary>Summary label</summary><p>a hidden body</p></details>")),
           "against published: lost 0 value(s)",
           "against published: 5 page(s) with less than half of the text")
    passed(box.check(with_pages(6, f"<details><summary>{'word ' * 10}</summary>"
                                     f"<p>{'word ' * 30}</p></details>")),
           "against published: lost 0 value(s)",
           "against published: 6 page(s) with less than half of the text")
    # A page that keeps only a summary is a page value, and its removal loses one.
    summary_only = pack()
    summary_only["docs"] = {
        f"output-{n}.html": page("<details><summary>Summary label</summary><p>a hidden body</p></details>")
        for n in range(2)}
    live = box.publish(summary_only)
    box.main({}, reference=live)
    removed = copy.deepcopy(summary_only)
    del removed["docs"]["output-0.html"]
    passed(box.check(removed), "against published: lost 1 value(s) in 1 kind(s)",
           "against reference: lost 1 value(s) in 1 kind(s)", " 1 page")
    box.publish(with_pages(0, ""))
    box.main({}, reference=box.published)
    passed(box.check(with_pages(6, f'<div hidden><p>{"word " * 30}</p></div><p>{"word " * 10}</p>')),
           "against published: lost 0 value(s)",
           "against published: 6 page(s) with less than half of the text")
    for form in ("<details><summary>s</summary><p>{}</p></details>", "<dialog><p>{}</p></dialog>",
                 "<noscript><p>{}</p></noscript>", "<iframe><p>{}</p></iframe>",
                 '<div style="display&#58;none"><p>{}</p></div>'):
        text = form.format("word " * 30) + f'<p>{"word " * 10}</p>'
        passed(box.check(with_pages(6, text)), "against published: lost 0 value(s)",
               "against published: 6 page(s) with less than half of the text")
    # What the check cannot see from the HTML itself is stated in its output and counted as present.
    limit = ("Visible text is judged from the page's HTML and inline styles only; text hidden by "
             "stylesheet rules, opacity, off-screen position or zero size is counted as present.")
    css = f'<style>.h{{display:none}}</style><div class="h">{"word " * 40}</div>'
    for seen in (css, f'<div style="opacity:0">{"word " * 40}</div>',
                 f'<div style="position:absolute;left:-9999px">{"word " * 40}</div>',
                 f'<div style="height:0;overflow:hidden">{"word " * 40}</div>'):
        passed(box.check(with_pages(5, seen)), "against published: lost 0 value(s)",
               "against published: 0 page(s) with less than half of the text", limit)
    for raw in ("", "<p></p>\n"):  # a page without a main part
        new = with_pages(0, "")
        new["docs"].update({f"output-{n}.html": raw for n in range(5)})
        stopped(box.check(new), "5 page", "STOP the loss reaches")
    passed(box.check(with_pages(4, "")), "4 page")
    passed(box.check(with_pages(6, f"<p>{'word ' * 10}</p>")), "against published: lost 0 value(s)",
           "against published: 6 page(s) with less than half of the text")
    passed(box.check(with_pages(6, f"<p>{'word ' * 30}</p>")), "against published: 0 page(s) with less than half")


def scripts_stay(box):
    """A script file that the published pack has is in the bundle too, and it has content."""
    def scripts(new):
        new["data"]["snapshot.js"] = script_file(new)
        new["data"]["register.js"] = 'window.REGISTER = {"rows": [{"id": "r1", "text": "a"}]};\n'
        new["docs"]["outputs.js"] = 'window.OUTPUTS = [{"id": "o1", "text": "a"}];\n'
        return new

    published = scripts(pack())
    box.publish(stamped(box, published))
    passed(box.check(stamped(box, published), names=False), "already published")
    passed(box.check(scripts(with_text("a new text"))), "pack-publication: passed")
    for half, name in (("data", "snapshot.js"), ("data", "register.js"), ("docs", "outputs.js")):
        for raw in (None, "", " \n", "window.A = {};\n", "window.A = [];\n", "window.A = null;\n", 'window.A = {"rows": []};\n'):
            for base in (published, scripts(with_text("a new text"))):  # equal apart from this, and not
                new = copy.deepcopy(base)
                new[half][name] = raw
                if raw is None:
                    del new[half][name]
                result = box.check(stamped(box, new))
                stopped(result, f"STOP a script file of the published pack is missing or empty: {name}")
                assert "already published" not in result[1], name
    for half, name, stub in (("data", "snapshot.js", 'window.PACK = {"x": 1};\n'),
                             ("data", "register.js", 'window.REGISTER = {"x": 1};\n'),
                             ("docs", "outputs.js", 'window.OUTPUTS = {"x": 1};\n')):
        for base in (published, scripts(with_text("a new text"))):
            new = copy.deepcopy(base)
            new[half][name] = stub
            result = box.check(stamped(box, new))
            stopped(result, f"STOP a script file of the published pack lost its content: {name}")
            assert "already published" not in result[1], name
    del new["docs"]["outputs.js"]
    stopped(box.push(new), "nothing was pushed")
    box.publish(pack())  # a pack without them does not ask for them
    passed(box.check(pack()), "pack-publication: passed")


def scripts_gutted_under_verdict(box):
    """A gutted script still stops the check when a verdict accepts the lost pages."""
    pages = pack()
    pages["data"]["snapshot.js"] = script_file(pages)
    pages["data"]["register.js"] = 'window.REGISTER = {"rows": [{"id": "r1", "text": "a"}]};\n'
    pages["docs"]["outputs.js"] = 'window.OUTPUTS = [{"id": "o1", "text": "a"}];\n'
    pages["docs"] = {**pages["docs"], **{f"output-{n}.html": f"<p>{'word ' * 40}{n}</p>\n" for n in range(8)}}
    published = box.publish(stamped(box, pages))
    box.main({}, reference=published)
    new = copy.deepcopy(pages)
    for n in range(5):
        new["docs"][f"output-{n}.html"] = "<p></p>\n"
    new["data"]["snapshot.js"] = 'window.PACK = {"x": 1};\n'
    path = box.home / "manifest.json"
    path.write_text(json.dumps(new["data"]["manifest.json"], indent=1))
    sh("python3", "-I", CHECK, "--stamp", str(path), "--names", str(box.names), cwd=box.dir)
    manifest = path.read_text()
    new["data"]["manifest.json"] = manifest
    text = json.dumps({"verdicts": [{
        "manifest_sha256": hashlib.sha256(manifest.encode()).hexdigest(),
        "reader_role": "independent reader", "date": "2026-01-03",
        "independence": "The reader did not make the bundle.",
        "lost": {"published": {"page": 5}, "reference": {"page": 5}}}]})
    box.main({VERDICTS: text})
    result = box.check(box.commit(new))
    stopped(result, "a verdict on main accepts this loss of this bundle",
            "STOP a script file of the published pack lost its content: snapshot.js")


def leaf_values(value, place=""):
    """The place of every value."""
    if isinstance(value, dict):
        for name, item in value.items():
            yield from leaf_values(item, f"{place}.{name}")
    elif isinstance(value, list):
        for item in value:
            yield from leaf_values(item, place + "[]")
    else:
        yield place


def with_register(new, packages, **more):
    """The pack with this rework register, and its copy in the script as the build makes it."""
    value = {"schema": "conveyor-rework/v1", "packages": packages, **more}
    new["data"]["rework.json"] = value
    new["data"]["snapshot.js"] = script_file(new, rework=value)
    return new


def other_writings(box):
    """A name over a line end, encoded, or in a file that is not plain text."""
    first, last = NAME.split()
    for text in (f"{first}\n{last}", f"{first}\r\n   {last}", f"{first}%20{last}", f"{first}%2520{last}",
                 f"{first}&amp;nbsp;{last}", f"Quil\u200blon {last}", f"{first} Ver\u00adbeke",
                 f"Quil&shy;lon {last}", f"Quillón {last}", f"<b>{first}</b>\n<i>{last}</i>",
                 f"<b>Quil</b>lon {last}"):
        for page in (False, True):
            result = box.check(with_text(text, page))
            stopped(result, "hit(s): private name")
            assert last.lower() not in result[1].lower(), result[1]
    box.name_list("Zoé Okoro", "12 34 56 78")
    stopped(box.check(with_text("by Zoe Okoro")), "hit(s): private name")
    for number in (12345678, 12345678.0):
        stopped(box.check(with_text(number)), "hit(s): private name")
    passed(box.check(with_text(112345678)))
    passed(box.check(with_text(True)))
    for raw in (gzip.compress(b"Zoe Okoro"), "Zoe Okoro".encode("utf-16"), b"a\x00b"):
        for half, name in (("data", "work.json.gz"), ("docs", "output-three.html")):
            new = with_text("a new text")
            new[half][name] = raw
            stopped(box.push(new), "a file is not plain text", "nothing was pushed")
            assert box.staged() == ""


def old_page_text(box):
    """A page is one text, but what the same published page already has is not new."""
    old = with_text(HITS["connection address"], page=True)
    box.publish(stamped(box, old))
    new = copy.deepcopy(old)
    new["docs"]["output-one.html"] += "<p>More text</p>\n"
    passed(box.check(new), "scan of the new text")
    new["docs"]["output-two.html"] += f"<p>{HITS['connection address']}</p>\n"
    stopped(box.check(new), "STOP 1 hit(s): connection address")


def hidden_kinds(box):
    """The name of a lost field or file can be a name."""
    old = pack()
    for card in old["data"]["work.json"]["cards"][:6]:
        card["quillon_verbeke"] = card["tamsin_note"] = "x"
    old["data"]["tamsin.json"] = {"rows": [{"id": f"t{n}", "text": "x"} for n in range(6)]}
    box.publish(old)
    for names in (True, False):
        result = box.check(pack(), names=names)
        stopped(result, "STOP the loss reaches", "6 work.json.cards[].<not shown>",
                "6 <not shown>.json.rows[].text")
        assert not re.search("quillon|verbeke|tamsin", result[1], re.I), result[1]
        assert "work.json.cards[].tamsin_note | " in box.report.read_text()


def verdict(new, **change):
    return {"manifest_sha256": manifest_sum(new), "reader_role": "independent reader",
            "date": "2026-01-03", "independence": "The reader did not make the bundle.",
            "lost": {"published": {"work.json.cards[].name": 6},
                     "reference": {"work.json.cards[].name": 6}}, **change}


def verdict_lifts(box):
    new = without(6)
    text = json.dumps({"verdicts": [verdict(new)]})
    box.write({VERDICTS: text})
    stopped(box.check(new), "STOP the loss reaches")
    box.main({VERDICTS: text})
    passed(box.check(new), "a verdict on main accepts this loss")
    stopped(box.check(without(7)), "STOP the loss reaches")
    other = copy.deepcopy(new)
    other["data"]["manifest.json"]["generated_at"] = "2026-01-02T00:00:00Z"
    stopped(box.check(other), "STOP the loss reaches")


def verdict_limits(box):
    new = without(6)
    new["data"]["work.json"]["cards"][9]["remark"] = HITS["e-mail address"]
    refresh(new)
    box.main({VERDICTS: json.dumps({"verdicts": [verdict(new)]})})
    stopped(box.check(new), "a verdict on main accepts this loss", "hit(s): e-mail address")
    for field in ("reader_role", "independence"):
        for value in ("", None):
            row = verdict(new, **{field: value})
            if value is None:
                del row[field]
            box.main({VERDICTS: json.dumps({"verdicts": [row]})})
            stopped(box.check(new), "is not complete")


def small_losses_add_up(box):
    first = without(4)
    passed(box.check(first))
    box.publish(first)
    second = without(8)
    stopped(box.check(second), "against published: lost 4 value(s)", "against reference: lost 8 value(s)")
    box.write({REFERENCE: json.dumps({"commit": box.git("rev-parse", "HEAD"), "manifest_sha256": "0" * 64})})
    stopped(box.check(second), "against reference: lost 8 value(s)", "STOP the loss reaches")
    box.main({}, reference=box.commit(first))
    stopped(box.check(second), "STOP not compared")  # a commit that nobody pushed
    live = sh("git", "-C", str(box.origin), "rev-parse", LIVE)[1].strip()
    box.main({}, reference=live)
    passed(box.check(second), "against reference: lost 4 value(s)")


def full_scan_once(box):
    old = with_text(HITS["telephone number"])
    old["data"]["manifest.json"].pop("publication_rule")
    box.publish(old)
    repeated = with_text(HITS["telephone number"])
    repeated["data"]["work.json"]["cards"][5]["remark"] = "a new text"
    refresh(repeated)
    stopped(box.push(repeated), "scan of the whole pack", "hit(s): telephone number")
    old["data"]["manifest.json"]["publication_rule"] = RULE
    box.publish(stamped(box, old))
    passed(box.push(repeated), "scan of the new text")


def stamped(box, content):
    """The commit of this pack with the present list and patterns in its manifest."""
    path = box.home / "manifest.json"
    path.write_text(json.dumps(content["data"]["manifest.json"], indent=1))
    sh("python3", "-I", CHECK, "--stamp", str(path), "--names", str(box.names), cwd=box.dir)
    new = copy.deepcopy(content)
    new["data"]["manifest.json"] = path.read_text()
    return box.commit(new)


def one_word(box):
    for line in ("Quillon", "name: Quillon"):
        box.name_list(line)
        result = box.push(with_text("a new text"))
        stopped(result, "line 2: a name of one word is written as", "nothing was pushed")
        assert "quillon" not in result[1].lower() and box.staged() == "", result[1]
    box.name_list("name: Quillon" + TRIAL)
    for text in ("Quillon's plan", "quillon-plan", "my_quillon_plan", "QUILLON.md"):
        result = box.push(with_text(text))
        stopped(result, "STOP 1 hit(s): private name", "nothing was pushed")
        assert "quillon" not in result[1].lower() and box.staged() == "", result[1]
    passed(box.push(with_text("Quillonia")))
    trial_counts(box)
    shared_cases()
    same_in_the_guard(box)
    one_reader()


def trial_counts(box):
    """The trial of a marked word: totals in the output, numbers per line in the private report."""
    box.name_list(NAME, "name: Tamsin")
    new = with_text("Tamsin, Tamsin's, Tamsin\u2019s, tamsin-plan, old-tamsin, a tamsin-b")
    new["data"]["work.json"].update({"tamsin_note": "x", "my_tamsin": "x", "by_tamsin_too": "TAMSIN.md"})
    refresh(new)
    stopped(box.check(new), "STOP names not checked", "line 3")
    before = sh("git", "-C", str(box.origin), "for-each-ref")
    code, out = sh("python3", "-I", CHECK, "--trial", box.commit(new), "--names", str(box.names),
                   "--private-report", str(box.report), cwd=box.dir)
    counts = "plain 1, possessive 2, hyphenated 3, joined 4"
    assert f"trial: {counts}" in out and "tamsin" not in out.lower(), out
    report = box.report.read_text()
    assert f"line 3: {counts}" in report and "tamsin" not in report.lower(), report
    assert report.count("line 3 | possessive | docs/design/data/work.json | card-3\n") == 2, report
    assert f"manifest_sha256 {manifest_sum(new)}" in out, "no checksum for the line of the list"
    assert sh("git", "-C", str(box.origin), "for-each-ref") == before, "a trial changed the remote"


def shared_cases():
    """The made-up lists and texts that every reader of the patterns and the list must agree on."""
    sys.path.insert(0, str(ROOT / "scripts/ci"))
    import public_text

    cases = json.loads((ROOT / CASES).read_text(encoding="utf-8"))
    for case in cases["lists"]:
        listed = public_text.read_names("\n".join(case["lines"]))
        if "entries" in case:
            assert not listed.problem, f"{case['name']}: {listed.problem}"
            assert [list(entry) for entry in listed.entries] == case["entries"], case["name"]
            assert listed.checksum() == case["checksum"], case["name"]
        else:
            assert listed.problem and list(listed.refused) == case["refused"], (case["name"], listed)
            assert not re.search("quillon|verbeke|1234", listed.problem, re.I), listed.problem
    names = public_text.Names(public_text.read_names("\n".join(cases["search_list"])))
    patterns = public_text.read_patterns()
    for case in cases["texts"]:
        found = public_text.find_all(case["text"], patterns, names)
        want = [(hit["kind"], hit["match"]) for hit in case["found"]]
        assert sorted(found) == want, f"{case['text']!r}: {sorted(found)}"


def same_in_the_guard(box):
    """The guard itself gives the result of every shared case."""
    cases = json.loads((ROOT / CASES).read_text(encoding="utf-8"))
    for case in cases["lists"]:
        box.names.write_text("\n".join(case["lines"]), encoding="utf-8")
        manifest = box.home / "stamped.json"
        manifest.write_text("{}")
        code, out = sh("python3", "-I", CHECK, "--stamp", str(manifest), "--names", str(box.names),
                       cwd=box.dir, ok=False)
        if "entries" in case:
            assert code == 0, f"{case['name']}: {out}"
            used = json.loads(manifest.read_text())["publication_check"]
            assert used["names"] == case["checksum"], case["name"]
        else:
            stopped((code, out), "the list of names cannot be used")
            assert [int(n) for n in re.findall(r"line (\d+):", out)] == case["refused"], case["name"]
    box.names.write_text("\n".join(cases["search_list"]), encoding="utf-8")
    new = pack(max(40, len(cases["texts"])))
    for card, case in zip(new["data"]["work.json"]["cards"], cases["texts"]):
        card["remark"] = case["text"]
    refresh(new)
    stopped(box.check(new), "hit(s): private name")
    rows = [line.split(" | ", 4) for line in box.report.read_text().splitlines()]
    found = sorted((row[3], row[1], row[4]) for row in rows if row[0] == "hit")
    want = sorted((f"card-{n}", hit["kind"], hit["match"])
                  for n, case in enumerate(cases["texts"]) for hit in case["found"])
    assert found == want, f"the guard differs in {set(found) ^ set(want)}"


# Each program that reads the private list or the patterns, with its run of the shared cases. The
# mask in the server is a later unit; it adds its reader and its test here, and no copy of a file.
READERS = {TEXT: shared_cases}


def one_reader():
    def having(text):
        found = sh("git", "-C", str(ROOT), "grep", "-lF", "-e", text, "--", ok=False)[1].split()
        return {path for path in found if not path.startswith(("scripts/ci/tests/", "docs/"))}

    assert having("public-text-patterns/v1") == {PATTERNS}, "another file with patterns"
    assert having("public-text-fixture/v1") == {CASES}, "another file with shared cases"
    for sign in ("public-text-patterns.json", "# salt:", "hex digits>`"):
        others = {p for p in having(sign) if not p.endswith((".json", ".md"))} - set(READERS)
        assert not others, f"a reader without a run of the shared cases: {sorted(others)}"
    guard = (ROOT / CHECK).read_text()
    assert "public_text.read_names(" in guard and "public_text.read_patterns(" in guard
    for path in (CHECK, TEXT):  # a runner may have an older Python than the CI package
        ast.parse((ROOT / path).read_text(), feature_version=(3, 12))


def list_changed(box):
    late = "Tamsin Okoro"
    old = with_text(f"asked by {late}")
    new = copy.deepcopy(old)
    new["data"]["work.json"]["cards"][5]["remark"] = "a new text"
    refresh(new)
    box.name_list(NAME, "Another Person")
    box.publish(stamped(box, old))
    passed(box.push(new), "scan of the new text")
    pushed = box.git("show", f"{box.staged()}:docs/design/data/manifest.json")
    used = json.loads(pushed)["publication_check"]
    assert set(used) == {"names", "patterns"}
    names = (NAME, "Another Person")
    for name in names:
        assert name not in pushed
    for text in ("\n".join(names), "\n".join(sorted(n.casefold() for n in names))):
        assert hashlib.sha256(text.encode()).hexdigest() != used["names"], "a plain checksum"
    box.name_list("Another Person", NAME)
    passed(box.push(new), "scan of the new text")
    before = box.staged()
    box.name_list(NAME, "Another Person", late)
    stopped(box.push(new), "scan of the whole pack", "hit(s): private name")
    stopped(box.push(old), "scan of the whole pack", "hit(s): private name")
    box.name_list(NAME, "Another Person")
    patterns = json.loads((box.dir / PATTERNS).read_text())
    patterns["patterns"].append({"kind": "extra", "regex": "Tamsin"})
    (box.dir / PATTERNS).write_text(json.dumps(patterns))
    stopped(box.push(new), "scan of the whole pack", "hit(s): extra")
    assert box.staged() == before


SCENARIOS = {
    1: (loss_limits, hidden_kinds, register_counts, emptied_pages, scripts_stay, scripts_gutted_under_verdict), 2: expected_withdrawals, 3: cannot_compare, 4: (hits_stop, old_page_text), 5: (spelling, other_writings),
    6: no_name_list, 7: harmless, 8: not_covered, 9: only_checked_content, 10: direct_push,
    12: every_mode, 13: second_look, 14: (nothing_new, new_decisions_stay_green, nothing_rides_along), 15: verdict_lifts, 16: verdict_limits,
    17: small_losses_add_up, 18: full_scan_once, 20: rule_required, 21: list_changed,
    22: one_word,
}
chosen = [n for n in SCENARIOS if ONLY in ("", f"PACKGUARD.{n}")]
if not chosen:
    sys.exit(f"pack_publication: unknown scenario {ONLY!r}")
failed = 0
for number in chosen:
    cases = SCENARIOS[number] if isinstance(SCENARIOS[number], tuple) else (SCENARIOS[number],)
    wrong = failed
    for case in cases:
        try:
            case(Box(f"s{number}-{case.__name__}"))
        except Exception as error:  # the other cases still run
            failed += 1
            print(f"FAIL: PACKGUARD.{number} {case.__name__}: {type(error).__name__}: {error}",
                  flush=True)
    if failed == wrong:
        print(f"ok: PACKGUARD.{number} passed ({len(cases)} case(s))", flush=True)
sys.exit(1 if failed else 0)
PY
