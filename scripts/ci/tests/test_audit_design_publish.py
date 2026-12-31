#!/usr/bin/env python3
"""#2856 — DESIGN-PUBLISH acceptance: executable gate, output provenance, truthful status.

@verify=DESIGN-PUBLISH.1 — the declared gate is discharged by an executable capability check
@verify=DESIGN-PUBLISH.2 — every output has its gate and commit, and none is retrospective or placeholder
@verify=DESIGN-PUBLISH.3 — closed only when P1 and P2 pass, otherwise held open with the gaps recorded
@verify=DESIGN-PUBLISH-PROVEN — the project is proven: every gate check passes now, and P2 is closed

`.1` to `.3` are the scenarios of issue #2856. PROVEN is an extra check that runs only by name. An open gap
is red for `.2` and PROVEN; `.3` is green for a reopened project whose gaps are on record, which does not mean
that the project is finished. The `*RuleTests` classes drive the rules in both directions on fixtures, without
the design pack. `--gap-record` prints what the gap record has to say for the installed snapshot.

Everything is judged on the installed design-pack snapshot, and each scenario prints which one. Nothing
here reads the live record: what only the live record can answer is printed as open.
"""

from __future__ import annotations

import copy
import html
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) and
    repin the manifest to the branch's own tracked inputs (actions.json,
    issues.json) — the installer keeps those two files as the branch's own and
    carries the bundle's manifest entries, and build-design-pack.sh repins them
    before check-data.cjs reads the index — so the assertions read the real index
    and pages instead of failing on a missing or half-materialised build artefact.
    """
    pack = ROOT / "docs" / "design"
    if (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file():
        return
    installer = ROOT / "scripts" / "ci" / "install-design-pack-pin.sh"
    completed = subprocess.run(
        ["bash", str(installer)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            "materialise the design pack failed (exit %s): %s"
            % (completed.returncode, (completed.stderr or completed.stdout)[-800:])
        )
    repin = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"),
            "--data-dir",
            str(pack / "data"),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if repin.returncode != 0:
        raise AssertionError(
            "repin the design-pack manifest failed (exit %s): %s"
            % (repin.returncode, (repin.stderr or repin.stdout)[-800:])
        )


class PackTestCase(unittest.TestCase):
    """A test that reads the design pack; the rule tests run without it."""

    @classmethod
    def setUpClass(cls) -> None:
        ensure_design_pack()


KEY = "DESIGN-PUBLISH"
ISSUE = 2856
PROJECT_ID = "01a1d039-0d39-7414-b43c-450de170ffe1"
CHECK_ID = "DESIGN-PUBLISH-capability-gate"
SCRIPT = ROOT / "scripts" / "check-design-publish-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
EVIDENCE_DIR = ROOT / "docs" / "evidence" / "rework" / KEY
GAP = EVIDENCE_DIR / "p2-provenance-gap.json"
LIVE = EVIDENCE_DIR / "2026-12-16-projects-get.json"
REOPEN = EVIDENCE_DIR / "projects-reopen.json"
REVIEW_REPAIR = EVIDENCE_DIR / "review-repair.md"
STATUS_REOPEN = EVIDENCE_DIR / "status-reopen.md"
PACK_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
PIN = ROOT / "docs" / "evidence" / "design-pack-snapshot-pin.json"
VERIFIER = ROOT / "scripts" / "verify-project.py"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
REPIN = ROOT / "docs" / "design" / "scripts" / "repin-manifest.py"
PACK = ROOT / "docs" / "design"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
# The two DESIGN-PUBLISH work packages the project board carries (ADR 0043): each names its
# requirement, its declared output and the scenarios this module tags. The delivery of the
# project is the delivery of these two work packages.
DESIGN_PUBLISH_WORK_PACKAGES = {
    "dbe8b400-3893-5e04-a21b-a28ad65028ce": {
        "output": "DESIGN-PUBLISH:architecture-design",
        "requirement": "RQ-02",
        "anchor": 3899,
    },
    "337326c8-b0c4-58ca-a4e7-acfe3d6cbb92": {
        "output": "DESIGN-PUBLISH:project-brief",
        "requirement": "RQ-02",
        "anchor": 3900,
    },
}
DESIGN_PUBLISH_SCENARIOS = ("DESIGN-PUBLISH.1", "DESIGN-PUBLISH.2", "DESIGN-PUBLISH.3")


def design_publish_work_packages() -> dict:
    """The DESIGN-PUBLISH work_package nodes of the A3 plan, keyed by id."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    return {
        str(node.get("id")): node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == PROJECT_ID
    }


MARKER = r"(?:TODO|TBD|FIXME|lorem ipsum|gate unrecorded|placeholder output)"
PLACEHOLDER = re.compile(rf"\b(?!TODO){MARKER}\b", re.IGNORECASE)
# TODO is also a word a page can write about. It is a placeholder at the start or the end of a sentence, in
# brackets and in a heading, and not in the middle of a sentence.
TODO_LEFT = re.compile(r"^\W*TODO\b|\bTODO\W*$|[(\[{][^)\]}]*\bTODO\b", re.IGNORECASE)
TODO = re.compile(r"\bTODO\b", re.IGNORECASE)
HEADING = re.compile(r"<(title|h[1-6])\b[^>]*>(.*?)</\1>", re.S | re.I)
# A sentence that says no marker is left. Only these forms count; any other use of a marker is a placeholder.
NO_PLACEHOLDER = re.compile(
    rf"\b(?:no|zero|without(?: any)?) {MARKER}(?:(?:, | or | and |, or ){MARKER})* (?:outputs?|pages?|markers?|text)\b"
    rf"|\bnone of the (?:outputs|pages|documents) (?:has|shows|carries|contains|is) (?:an? )?{MARKER}\b",
    re.IGNORECASE,
)


def has_placeholder(page: str) -> bool:
    if PLACEHOLDER.search(NO_PLACEHOLDER.sub(" ", visible_text(page))):
        return True
    headings = (visible_text(text) for _, text in HEADING.findall(SCRIPTS.sub(" ", page)))
    return any(TODO.search(NO_PLACEHOLDER.sub(" ", heading)) for heading in headings) or any(
        TODO_LEFT.search(NO_PLACEHOLDER.sub(" ", sentence)) for sentence in sentences(page)
    )


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    # Register before exec: dataclasses resolves the module via sys.modules while the class
    # body runs (Python <= 3.14 raises AttributeError on a module absent from sys.modules).
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def parse_outputs_index(text: str) -> dict | None:
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        return None
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body.strip())


SCRIPTS = re.compile(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", re.S | re.I)
BLOCK = re.compile(r"</?(?:p|li|td|th|h[1-6]|div|dd|dt|br|ul|ol|tr|table)\b[^>]*>", re.I)


def visible_text(page: str) -> str:
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", SCRIPTS.sub(" ", page)))).strip()


def sentences(page: str) -> list[str]:
    blocks = BLOCK.split(SCRIPTS.sub(" ", page))
    return [s for block in blocks for s in re.split(r"(?<=[.!?;:]) ", visible_text(block))]


def load_toml(path: Path) -> dict:
    import tomllib

    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_verifier():
    """The repository's own verifier, so the negative fixture is its real gate rule."""
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "verify_project", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_checker():
    import importlib.util

    spec = importlib.util.spec_from_file_location("check_design_publish_gate", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure rule: gate, commit, real owner and no placeholder content."""
    problems: list[str] = []
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        ident = str(entry.get("id"))
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{ident}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{ident}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in ("FR Test", "conveyor-e2e"):
            problems.append(f"{ident}: owner {owner!r} is not a real author")
        page = pages.get(ident, "")
        if has_placeholder(page):
            problems.append(f"{ident}: placeholder or unrecorded gate content")
    return problems


UUID = re.compile(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")
COMMIT = re.compile(r"[0-9a-f]{40}")
PAGE_FIELDS = ("kind", "version", "hash", "status", "owner", "gate", "commit")
BODY_WORDS = 40  # the text without the frame, the headings and the title; also for a page with an attachment

# The meeting that is called a retrospective, such as "PI 3 retrospective - findings".
MEETING = re.compile(
    r"\b(?:PI|sprint|iteration) \d+ retrospective(?= *(?:$|[-–—:]|findings\b|actions\b|notes\b))", re.IGNORECASE
)
LATE = r"retrospectively|after the fact|after closure|in bulk"
MADE = r"(?:recorded|authored|written|created|composed|reconstructed|compiled|drafted|generated|published)"
RETROSPECTIVE = re.compile(
    rf"\bretrospective(?:ly)?\b|\bback-?fill(?:ed)?\b|\bbulk[- ](?:authored|authoring)\b|\b{MADE} (?:{LATE})\b",
    re.IGNORECASE,
)
# A page that says of itself that it was made afterwards. The word alone is not enough: a page may name
# another document, a retrospective meeting, or say that nothing retrospective is left.
DOCUMENT = r"(?:document|brief|claim|review|output|page|artefact|evidence|record|catalog|diagram|matrix|plan|report)"
SAYS_RETROSPECTIVE = re.compile(
    rf"^(?:metadata )?retrospective (?:[\w-]+ )?{DOCUMENT}\b"
    rf"|^(?:{MADE}|back-?filled) (?:{LATE}|on \S+ (?:{LATE}))\b"
    rf"|^(?:retrospectively|bulk)[- ]{MADE}\b"
    rf"|\bthis retrospective (?:[\w-]+ ){{0,2}}{DOCUMENT}\b"
    rf"|\b(?:this|the) (?:[\w-]+ )?{DOCUMENT} (?:is|was|has been) (?:a )?"
    rf"(?:retrospective\b|back-?filled\b|bulk[- ]authored\b|(?:retrospectively )?{MADE} (?:{LATE})\b|retrospectively {MADE}\b)",
    re.IGNORECASE,
)


def retrospective_title(title: str) -> bool:
    return bool(RETROSPECTIVE.search(MEETING.sub(" ", title)))


def main_part(page: str) -> str:
    """The page between the site's header and footer, also when a tag is missing."""
    found = re.search(r"<main\b[^>]*>(.*?)(?:</main>|<footer\b|\Z)", page, re.S | re.I)
    return found.group(1) if found else re.sub(r"<(head|header|footer)\b.*?</\1>", " ", page, flags=re.S | re.I)


def body_words(page: str, title: str) -> int:
    """How much the page says besides its provenance table, its headings, its title and its links."""
    drop = r'<(h[1-6]|dl|nav)\b.*?</\1>|<p class="output-feedback">.*?</p>|<span class="muted">.*?</span>'
    text = visible_text(re.sub(drop, " ", main_part(page), flags=re.S | re.I))
    return len(text.replace(title, " ").split())


def retrospective_page(page: str) -> bool:
    """A heading or a sentence on the page says that the page itself was made afterwards."""
    part = main_part(page)
    headings = re.findall(r"<title\b[^>]*>(.*?)</title>", page, re.S | re.I)
    headings += re.findall(r"<h1\b[^>]*>(.*?)</h1>", part, re.S | re.I)
    if any(retrospective_title(visible_text(heading).removesuffix(" · conveyor documents")) for heading in headings):
        return True
    return any(SAYS_RETROSPECTIVE.search(sentence) for sentence in sentences(part))


def disagreements(entry: dict, page: str) -> list[str]:
    """The provenance fields that the page does not show exactly as the index has them."""
    provenance = entry.get("provenance") or {}
    return [
        field
        for field in PAGE_FIELDS
        if set(re.findall(rf'data-provenance-{field}="([^"]*)"', page)) != {str(provenance.get(field))}
    ]


# `programme-record.py --check` asks the live engine, which CI cannot reach. DESIGN_PUBLISH_LIVE=1 runs it.
LIVE_CHECKS = () if os.environ.get("DESIGN_PUBLISH_LIVE") == "1" else (f"{KEY}-charter",)
PROOF = "scripts/ci/tests/design_publish_proof.sh"


def output_defects(entry: dict, page: str | None) -> list[str]:
    """What keeps one output from being closure evidence, by the words P2 uses for it."""
    provenance, title, text = entry.get("provenance") or {}, str(entry.get("title")), page or ""
    gate, commit = str(provenance.get("gate")), str(provenance.get("commit"))
    titled = retrospective_title(title)
    thin, attached = page is not None and body_words(text, title) < BODY_WORDS, bool(entry.get("attachments"))
    found = {
        "without gate": not UUID.fullmatch(gate) or set(gate) == {"0", "-"},
        "without commit": not COMMIT.fullmatch(commit) or set(commit) == {"0"},
        "without owner": provenance.get("owner") in (None, "", "FR Test", "conveyor-e2e"),
        "without page": page is None,
        "retrospective": titled,
        "retrospective page": not titled and retrospective_page(text),
        "attachment-only": thin and attached,
        "without text": thin and not attached,
        "placeholder": has_placeholder(text),
        "unrecorded commit page": 'data-provenance-commit="unrecorded"' in text,
        "index and page disagree": page is not None and bool(disagreements(entry, text)),
    }
    return [label for label, present in found.items() if present]


def measure_provenance(outputs: list[dict], pages: dict[str, str]) -> dict:
    """P2, read from the outputs and their pages. Nothing here is a recorded claim."""
    defects: dict[str, list[str]] = {}
    for entry in outputs:
        for label in output_defects(entry, pages.get(str(entry.get("id")))):
            defects.setdefault(label, []).append(str(entry.get("id")))
    return {
        "outputs": len(outputs),
        "titles": {str(entry.get("id")): entry.get("title") for entry in outputs},
        "state": "CLOSED" if outputs and not defects else "OPEN",
        "defects": defects,
    }


def provenance_problems(measured: dict) -> list[str]:
    """DESIGN-PUBLISH.2: every output that is no closure evidence, named."""
    titled = {ident: f"{ident} ({title})" for ident, title in measured["titles"].items()}
    problems = [
        f"{len(named)} {label}: {'; '.join(titled[ident] for ident in named)}"
        for label, named in measured["defects"].items()
    ]
    return problems or ([] if measured["outputs"] else ["the project publishes no output"])


def gap_record(p1: list[str], measured: dict, bundle: str) -> dict:
    """What the gap record has to say: every defect with its outputs, the P1 problems and the snapshot."""
    return {
        "bundle": bundle,
        "outputs": measured["outputs"],
        "p1": p1,
        "defects": {label: sorted(measured["defects"][label]) for label in sorted(measured["defects"])},
    }


def claim_problems(claim: dict, p1: list[str], measured: dict, bundle: str) -> list[str]:
    """Where the recorded gap is not equal to the measured one. A kind of defect nobody foresaw counts too."""
    problems = [
        f"the gap record says {name}={json.dumps(claim.get(name))}, measured is {json.dumps(value)}"
        for name, value in gap_record(p1, measured, bundle).items()
        if claim.get(name) != value
    ]
    if (p1 or measured["state"] != "CLOSED") and not re.search(r"#\d+", str(claim.get("owner") or "")):
        problems.append("the gap is open and the record names no issue that owns it")
    return problems


def capability_problems(gate_checks: list[str], result: str, reviews: list[str]) -> list[str]:
    """P1: the manifest carries the capability check, it passes, and a closure review counts."""
    problems = []
    if CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest's gate_checks")
    if result != "pass":
        problems.append(f"{CHECK_ID}: {result}")
    if not reviews:
        problems.append("no closure review that may count as evidence is published")
    return problems


def when(text: object) -> datetime | None:
    try:
        moment = datetime.fromisoformat(str(text))
    except ValueError:
        return None
    return moment if moment.tzinfo else moment.replace(tzinfo=timezone.utc)


def open_items(page: str) -> list[str] | None:
    """The lines of a closure review's section "Open items", or None when it has no such section.

    As `closure_review_open_items` in crates/actions/src/programme.rs, which wants a line that starts with
    exactly "## Open items" and reads up to the next "## ". Read here from the rendered page: a level two
    heading, the same capitals.
    """
    section = re.search(r"<h2\b[^>]*>\s*Open items.*?</h2>(.*?)(?=<h2\b|\Z)", main_part(page), re.S)
    if not section:
        return None
    lines = BLOCK.sub("\n", re.sub(r"<!--.*?-->", " ", section.group(1), flags=re.S)).splitlines()
    return [line for line in map(visible_text, lines) if line and not line.startswith("<!--")]


def says_nothing_is_open(page: str) -> bool:
    """The section is empty or says only "None" or "No open items": `closure_review_items_are_none` there."""
    items = open_items(page)
    return items == [] or items is not None and (len(items) == 1 and items[0].rstrip(".").strip().lower() in ("none", "no open items"))


def false_reviews(row: dict, reviews: list[dict], pages: dict[str, str]) -> list[str]:
    """The closure reviews published after the reopening that say nothing is open. Ask only while a gap is."""
    since = when((row.get("meta") or {}).get("reopened_at"))
    return [
        str(review["id"])
        for review in reviews
        if (since is None or (when(review.get("published_at")) or since) > since)
        and says_nothing_is_open(pages.get(str(review["id"]), ""))
    ]


def counting_reviews(row: dict, reviews: list[dict], pages: dict[str, str], gap: bool) -> list[str]:
    """The closure reviews that may count for P1: with the section "Open items", and not false about P2's gap."""
    false = false_reviews(row, reviews, pages) if gap else []
    return [
        str(review["id"])
        for review in reviews
        if str(review["id"]) not in false and open_items(pages.get(str(review["id"]), "")) is not None
    ]


def closed_again(row: dict, approvals: list[dict]) -> list[str]:
    """The gates whose newest approval since the reopening is approved, as `latest_gate_tx` reads them."""
    since = when((row.get("meta") or {}).get("reopened_at"))
    found = []
    for gate in ("closure", "projects.close"):
        later = [a for a in approvals if a.get("gate") == gate and since and when(a["created_at"]) > since]
        newest = max(later, key=lambda a: (when(a["created_at"]), a["id"]), default={})
        if newest.get("status") == "approved":
            found.append(f"{gate} {newest['id']}")
    return found


def status_problems(
    row: dict, p1: list[str], measured: dict, reviews: list[dict], pages: dict[str, str], approvals: list[dict]
) -> list[str]:
    """DESIGN-PUBLISH.3: closed only when P1 and P2 pass, otherwise governed open. The row's words are not judged."""
    if not p1 and measured["state"] == "CLOSED":
        return []
    status, meta = row.get("status"), row.get("meta") or {}
    if status in ("closed", "archived"):
        parts = [part for part, fails in (("P1", p1), ("P2", measured["state"] != "CLOSED")) if fails]
        return [f"the row is {status} while {' and '.join(parts)} {'fail' if len(parts) > 1 else 'fails'}"]
    if status not in ("active", "draft", "paused"):
        return [f"status {status!r} is neither closed nor held open"]
    problems = [
        f"the row is open with gaps and its {field} is empty"
        for field in ("reopened_at", "reopen_decision_ref", "reopen_reason", "reopen_scope")
        if not str(meta.get(field) or "").strip()
    ]
    if str(meta.get("reopened_at") or "").strip() and not when(meta["reopened_at"]):
        problems.append(f"reopened_at {meta['reopened_at']!r} is no time")
    problems += [f"approved after the reopening, with the gaps still there: {a}" for a in closed_again(row, approvals)]
    problems += [
        f"the closure review {review} says that nothing is open, with the gaps still there"
        for review in false_reviews(row, reviews, pages)
    ]
    return problems


def proof_problems(
    gate_checks: list[str], results: dict[str, dict], measured: dict, status: list[str], verdict: str
) -> list[str]:
    """DESIGN-PUBLISH-PROVEN: why the project is not proven.

    No gate check is left out. None of them reads this result: `scenario-proof` runs
    design_publish_proof.sh without an argument, which leaves DESIGN-PUBLISH-PROVEN out.
    """
    problems = [] if gate_checks else ["the manifest declares no gate checks"]
    for identifier in gate_checks:
        row = results.get(identifier) or {"result": "did not run"}
        if row["result"] != "pass":
            problems.append(f"{identifier}: {row['result']}: {str(row.get('detail') or '')[:400]}")
    if measured["state"] != "CLOSED":
        found = ", ".join(f"{len(named)} {label}" for label, named in measured["defects"].items())
        problems.append(f"P2 is {measured['state']}: {found or 'no output'}")
    problems += status
    if verdict == "green" and problems:
        problems.append("the committed receipt says green for a project that is not proven")
    return problems


def snapshot_name() -> str:
    """The installed snapshot, for every result that was judged against it; it must be the pinned one."""
    manifest = json.loads((PACK / "data" / "manifest.json").read_text(encoding="utf-8"))
    bundle = "no pin"
    if PIN.is_file():
        pin = json.loads(PIN.read_text(encoding="utf-8"))
        if pin["generated_at"] != manifest["generated_at"]:
            raise AssertionError(
                f"the installed design pack is of {manifest['generated_at']}, "
                f"the pin names {pin['generated_at']}"
            )
        bundle = f"bundle {pin['bundle_commit'][:12]}"
    return f"{bundle}, git_sha {manifest['git_sha'][:12]}, generated {manifest['generated_at']}"


def published_outputs() -> tuple[list[dict], dict[str, str]]:
    """The DESIGN-PUBLISH outputs of the installed snapshot and the pages that exist for them."""
    index = parse_outputs_index(PACK_INDEX.read_text(encoding="utf-8")) or {}
    mine = [o for o in index.get("outputs") or [] if o.get("project_id") == PROJECT_ID]
    pages = {
        str(entry["id"]): (PACK / entry["path"]).read_text(encoding="utf-8", errors="replace")
        for entry in mine
        if (PACK / entry["path"]).is_file()
    }
    return mine, pages


def pinned_bundle() -> str:
    return json.loads(PIN.read_text(encoding="utf-8"))["bundle_commit"]


def closure_reviews(outputs: list[dict]) -> list[dict]:
    return [o for o in outputs if o.get("category") == "closure-review"]


def snapshot_approvals() -> list[dict]:
    work = json.loads((PACK / "data" / "work.json").read_text(encoding="utf-8"))
    return [a for a in work["approvals"] if a.get("project_id") == PROJECT_ID]


def snapshot_row() -> dict:
    programme = json.loads((PACK / "data" / "programme.json").read_text(encoding="utf-8"))
    return next(p for p in programme["projects"] if p["id"] == PROJECT_ID)


def measured_capability(outputs: list[dict], pages: dict[str, str], measured: dict) -> list[str]:
    """P1 now: the capability check is run, its recorded result is not read."""
    done = subprocess.run(
        [sys.executable, "-I", str(SCRIPT), "--snapshot", str(PACK / "data")],
        cwd=ROOT, capture_output=True, text=True,
    )
    if done.returncode:
        print(done.stdout + done.stderr, file=sys.stderr)
    return capability_problems(
        load_toml(MANIFEST)["project"]["gate_checks"],
        "fail" if done.returncode else "pass",
        counting_reviews(snapshot_row(), closure_reviews(outputs), pages, bool(measured["defects"])),
    )


def measured_checks(receipt: dict) -> dict[str, dict]:
    """Every gate check judged now. One that needs the live record is open, whatever was recorded."""
    old = {c["id"]: c["result"] for c in receipt.get("checks", [])}
    results = {
        name: {
            "result": "open",
            "detail": f"needs the live record and was not run; the receipt of {receipt['generated_at']} "
            f"recorded {old.get(name)}, which is no fresh result",
        }
        for name in LIVE_CHECKS
    }
    with tempfile.TemporaryDirectory() as tmp:
        for kind in ("snapshot", "command"):
            done = subprocess.run(
                [sys.executable, "-I", str(VERIFIER), "--project", KEY, "--snapshot",
                 str(PACK / "data"), "--evidence-dir", tmp, "--kind", kind,
                 "--exclude", ",".join(LIVE_CHECKS)],
                cwd=ROOT, capture_output=True, text=True,
            )
            written = Path(tmp) / f"{KEY}.json"
            if not written.is_file():
                raise AssertionError(f"verify-project wrote no receipt: {done.stdout}{done.stderr}")
            for check in json.loads(written.read_text(encoding="utf-8"))["checks"]:
                results.setdefault(check["id"], check)
            written.unlink()
    return results


def status_and_record_problems(outputs: list[dict], pages: dict[str, str], p1: list[str], measured: dict) -> list[str]:
    gap = json.loads(GAP.read_text(encoding="utf-8"))
    return status_problems(
        snapshot_row(), p1, measured, closure_reviews(outputs), pages, snapshot_approvals()
    ) + claim_problems(gap, p1, measured, pinned_bundle())


def not_finished(p1: list[str], measured: dict) -> str:
    """What a green .3 does not say. Empty when no gap is left."""
    gaps = len(p1) + sum(map(len, measured["defects"].values()))
    if not gaps and measured["state"] == "CLOSED":
        return ""
    return f"this does not mean that the project is finished: {gaps} gaps are open, and it may not be closed"


def report(scenario: str, problems: list[str]) -> None:
    """The verdict with the snapshot it was judged on, in the lines the harness shows."""
    print(f"{scenario}: snapshot: {snapshot_name()}")
    for problem in problems:
        print(f"{scenario}: red: {problem}")


class CapabilityManifestTests(PackTestCase):
    def test_manifest_discharges_the_gate(self):
        """@verify=DESIGN-PUBLISH.1 — the manifest carries an executable check that exits 0."""
        manifest = load_toml(MANIFEST)
        project = manifest.get("project", {})
        self.assertEqual(project.get("key"), KEY)
        self.assertTrue(str(project.get("gate") or "").strip())
        self.assertIn(CHECK_ID, project.get("gate_checks") or [])
        rows = [r for r in manifest["check"] if r.get("id") == CHECK_ID]
        self.assertEqual(len(rows), 1)
        check = rows[0]
        self.assertEqual(check.get("kind"), "command")
        self.assertIn("scripts/check-design-publish-gate.py", check.get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--self-test"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("self-test OK", completed.stdout)

        module = load_checker()
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        if (ROOT / "docs" / "design" / "data" / "programme.json").is_file():
            live = subprocess.run(
                [sys.executable, "-I", str(SCRIPT)],
                cwd=str(ROOT),
                capture_output=True,
                text=True,
            )
            self.assertEqual(live.returncode, 0, live.stdout + live.stderr)
            self.assertIn("PASS project=DESIGN-PUBLISH", live.stdout)

        verifier = load_verifier()
        required, detail = verifier.gate_problem(
            {"project": {"key": KEY, "gate": "x", "gate_checks": []}}, {"status": "active"}, []
        )
        self.assertTrue(required)
        self.assertIn("no executable checks", detail)
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, [])
        self.assertTrue(required)
        self.assertIn("did not run", detail)
        all_pass = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        self.assertEqual(
            verifier.gate_problem(manifest, {"status": "active"}, all_pass), (True, None)
        )
        capability_fail = [
            {
                "id": identifier,
                "result": "fail" if identifier == CHECK_ID else "pass",
            }
            for identifier in project["gate_checks"]
        ]
        required, detail = verifier.gate_problem(manifest, {"status": "active"}, capability_fail)
        self.assertTrue(required)
        self.assertIn(CHECK_ID, detail)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        self.assertEqual(receipt.get("manifest"), f"acceptance/programme/{KEY}.toml")
        self.assertRegex(str(receipt.get("snapshot", {}).get("git_sha")), r"^[0-9a-f]{40}$")
        by_id = {r["id"]: r for r in receipt.get("checks", [])}
        self.assertEqual(by_id[CHECK_ID]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-contract"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-review"]["result"], "pass")
        self.assertEqual(by_id["DESIGN-PUBLISH-capability-gate"]["exit"], 0)

        outputs, pages = published_outputs()
        problems = measured_capability(outputs, pages, measure_provenance(outputs, pages))
        report("DESIGN-PUBLISH.1", problems)
        print("DESIGN-PUBLISH.1: open: the live record was not read; this is P1 on the snapshot")
        self.assertEqual(problems, [], "P1 fails")

        # The two DESIGN-PUBLISH work packages are declared by the A3 plan with their requirement,
        # their declared output and their requirement and declared output; the project is declared `no behavioural scenario yet` (its scenario rows are administrative audit rows), so its work packages carry no behavioural scenario trace — the delivery identity of the
        # project board (ADR 0043).
        nodes = design_publish_work_packages()
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        project = next(p for p in plan["projects"] if p["key"] == "DESIGN-PUBLISH")
        self.assertEqual(project.get("scenario_status"), "no behavioural scenario yet")
        self.assertEqual(project.get("scenario_ids"), [])
        self.assertEqual(set(nodes), set(DESIGN_PUBLISH_WORK_PACKAGES))
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            node = nodes[wp_id]
            self.assertEqual(node.get("outputs"), [expected["output"]], wp_id)
            self.assertEqual(node.get("requirements"), [expected["requirement"]], wp_id)
            self.assertEqual(node.get("scenarios"), [], wp_id)
            self.assertIn(node.get("status"), ("open", "accepted"), wp_id)


class PackMaterialisationTests(PackTestCase):
    def test_manifest_repin_rule_refuses_a_stale_manifest_and_accepts_the_repinned_one(self):
        """@verify=DPPACK.1 — the materialised manifest attests the tree; a stale entry is refused."""
        # Positive: the materialised pack's manifest attests every data file on disk. The pinned
        # installer keeps the branch's own tracked actions.json and issues.json and carries the
        # bundle's manifest entries, so a clean-checkout materialisation that stops after the
        # install fails here and in the capability gate's check-data.cjs.
        self.assertTrue(
            (PACK / "data" / "manifest.json").is_file(), "the design pack is not materialised"
        )
        current = subprocess.run(
            [sys.executable, "-I", str(REPIN), "--data-dir", str(PACK / "data"), "--check"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        self.assertEqual(current.returncode, 0, current.stdout + current.stderr)

        # Negative fixture: a manifest entry whose sha256 disagrees with the file on disk is
        # refused by --check naming the changed file, passes after the repin rewrites it, and is
        # refused again when the file changes after the repin. The copied script resolves its
        # repository root from its own path, so the fixture stays inside the temp tree.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            scripts = root / "docs" / "design" / "scripts"
            data = root / "docs" / "design" / "data"
            scripts.mkdir(parents=True)
            data.mkdir(parents=True)
            repin = scripts / "repin-manifest.py"
            repin.write_text(REPIN.read_text(encoding="utf-8"), encoding="utf-8")
            sample = data / "sample.json"
            sample.write_text('{"a": 1}\n', encoding="utf-8")
            manifest = {
                "schema": "design-snapshot/v1",
                "files": [
                    {
                        "path": "sample.json",
                        "sha256": "0" * 64,
                        "bytes": len(sample.read_bytes()),
                        "records": 0,
                    }
                ],
            }
            (data / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")

            def run_repin(*args):
                return subprocess.run(
                    [sys.executable, "-I", str(repin), "--data-dir", str(data), *args],
                    cwd=str(root),
                    capture_output=True,
                    text=True,
                )

            stale = run_repin("--check")
            self.assertEqual(stale.returncode, 1, stale.stdout + stale.stderr)
            self.assertIn("sample.json", stale.stdout + stale.stderr)

            rewritten = run_repin()
            self.assertEqual(rewritten.returncode, 0, rewritten.stdout + rewritten.stderr)
            self.assertIn("1 changed", rewritten.stdout)
            fixed = run_repin("--check")
            self.assertEqual(fixed.returncode, 0, fixed.stdout + fixed.stderr)

            sample.write_text('{"a": 2}\n', encoding="utf-8")
            drifted = run_repin("--check")
            self.assertEqual(drifted.returncode, 1, drifted.stdout + drifted.stderr)
            self.assertIn("sample.json", drifted.stdout + drifted.stderr)


GATE = "0a1b2c3d-1111-7222-8333-0123456789ab"
TEXT = "The pack is built from the record and served as static pages. " * 10


def render(entry: dict, body: str = f"<p>{TEXT}</p>", shown: dict | None = None) -> str:
    """A made-up page in the site's frame; `shown` is the provenance it prints, by default the index's."""
    provenance = entry["provenance"] | (shown or {})
    fields = " ".join(f'data-provenance-{f}="{provenance[f]}"' for f in PAGE_FIELDS)
    return (
        f"<html><head><title>{entry['title']} · conveyor documents</title></head><body><header>C conveyor / "
        f"Documents source</header><main><dl {fields}><dt>Gate</dt><dd>{provenance['gate']}</dd></dl>"
        f"<h1>{entry['title']}</h1>{body}</main><footer>{'Rendered from the made-up pack at publish time. ' * 6}"
        "</footer></body></html>"
    )


def sound_outputs() -> tuple[list[dict], dict[str, str]]:
    """Two made-up outputs that close P2."""
    rows = [
        {
            "id": name,
            "title": f"Architecture Design {name}",
            "attachments": [],
            "provenance": {
                "kind": "architecture-design", "version": 1, "hash": "b" * 64, "status": "active",
                "owner": "georgiedekker", "gate": GATE, "commit": "a" * 40,
            },
        }
        for name in ("o1", "o2")
    ]
    return rows, {row["id"]: render(row) for row in rows}


class ProvenanceRuleTests(unittest.TestCase):
    """The rules of DESIGN-PUBLISH.2 and the gap record in both directions. No design pack, made-up data."""

    def judge(self, title=None, body=None, shown=None, attachments=None, page=None, **provenance) -> list[str]:
        """The defects of one output that is sound except for what is given. The page is rendered from it."""
        rows, _ = sound_outputs()
        entry = rows[0]
        entry["provenance"].update(provenance)
        entry["title"] = title or entry["title"]
        entry["attachments"] = attachments or []
        if page is None:
            page = render(entry, f"<p>{TEXT}</p>" if body is None else body, shown)
        return output_defects(entry, page)

    def test_a_gate_is_an_approval_id_and_a_commit_is_a_full_sha(self):
        self.assertEqual(self.judge(), [])
        for gate in ("none", "Gate unrecorded", "pending", "n/a", "approved", GATE[:-1], GATE.replace("a", "g"),
                     "00000000-0000-0000-0000-000000000000"):
            with self.subTest(gate=gate):
                self.assertIn("without gate", self.judge(gate=gate))
        for commit in ("pending", "n/a", "none", "HEAD", "a" * 7, "a" * 41, "g" * 40, "0" * 40):
            with self.subTest(commit=commit):
                self.assertEqual(self.judge(commit=commit), ["without commit"])

    def test_the_page_shows_what_the_index_records(self):
        for field in PAGE_FIELDS:
            with self.subTest(field):
                self.assertEqual(self.judge(shown={field: "c" * 40}), ["index and page disagree"])
        entry = sound_outputs()[0][0]
        two = render(entry) + render(entry, shown={"commit": "c" * 40})
        self.assertEqual(output_defects(entry, two), ["index and page disagree"])
        self.assertIn("index and page disagree", self.judge(page=f"<main><p>{TEXT}</p></main>"))

    def test_every_page_has_text_of_its_own(self):
        self.assertIn("without text", self.judge(page=""))
        for body in ("", "<h2>Purpose</h2>", "<h2>Purpose</h2><p>See the plan.</p>", "<p>stub</p>" * 5):
            with self.subTest(body=body):
                self.assertEqual(self.judge(body=body), ["without text"])
        cut = render(sound_outputs()[0][0], "")
        self.assertEqual(self.judge(page=cut[: cut.index("</main>")]), ["without text"], "a page cut off")
        self.assertEqual(self.judge(body="<p>" + "word " * BODY_WORDS + "</p>"), [])
        self.assertEqual(self.judge(body="<p>" + "word " * (BODY_WORDS - 1) + "</p>"), ["without text"])

    def test_a_diagram_with_a_real_caption_is_an_output_and_a_bare_one_is_not(self):
        # #2856 counts pages that only attach a picture as thin, and accepts no exception by file type.
        picture = '<figure><img src="a.svg" alt="x"><figcaption>{}</figcaption></figure>'
        caption = "The reader opens the site, which reads the built pack and never the record itself. " * 4
        self.assertEqual(self.judge(body=picture.format("rendered svg"), attachments=[{}]), ["attachment-only"])
        self.assertEqual(self.judge(body=picture.format(caption), attachments=[{}]), [])
        self.assertEqual(self.judge(body=picture.format(caption)), [])
        for count, defects in ((BODY_WORDS, []), (BODY_WORDS - 1, ["attachment-only"])):
            with self.subTest(words=count):
                self.assertEqual(self.judge(body=picture.format("word " * count), attachments=[{}]), defects)

    def test_an_output_titled_as_made_afterwards_is_refused(self):
        for title in ("Brief (retrospective, 2020-01-01)", "Brief, retrospectively authored", "Design (bulk back-fill)",
                      "Brief, backfilled", "Brief, authored after the fact", "Plan (bulk-authored)",
                      "PI 3 retrospective - findings (retrospective, 2020-01-01)", "Tranche 0 retrospective closure review"):
            with self.subTest(title=title):
                self.assertEqual(self.judge(title=title), ["retrospective"])
        for title in ("PI 3 retrospective - findings", "Sprint 12 retrospective", "PI 3 retrospective — actions"):
            with self.subTest(title=title):
                self.assertEqual(self.judge(title=title), [])

    def test_a_page_that_says_it_was_made_afterwards_is_refused_under_any_title(self):
        for text in (
            "This brief is retrospective and dated 2020-01-01.", "Recorded retrospectively on 2020-01-01.",
            "Retrospective catalog artefact for the project.", "Findings. This retrospective Phase-G review stands.",
            "The claim is retrospective.", "This document was written after the fact.",
            "This page was authored in bulk.", "This record was back-filled from the closure.",
        ):
            with self.subTest(text=text):
                self.assertEqual(self.judge(body=f"<p>{TEXT}</p><p>{text}</p>"), ["retrospective page"])
        rows, _ = sound_outputs()
        old = render({**rows[0], "title": "Brief (retrospective, 2020-01-01)"})
        self.assertEqual(self.judge(page=old), ["retrospective page"], "only the title in the index was renamed")
        for text in (
            "No retrospective output remains.", "None of these pages was written retrospectively.",
            "This page is not retrospective.", "This brief was not written after the fact.",
            "PI 3 retrospective - findings: the team wants smaller changes.",
            "This retrospective lists what the team learned.", "The project had a retrospective rework.",
            "The contract &#x27;Delivery contract (retrospective, 2020-01-01)&#x27; is superseded.",
        ):
            with self.subTest(text=text):
                self.assertEqual(self.judge(body=f"<p>{TEXT}</p><p>{text}</p>"), [])

    def test_a_placeholder_is_refused_and_a_sentence_that_none_is_left_is_not(self):
        for text in ("TODO", "[TODO]", "TODO: write this part.", "TODO write this part.", "Gate unrecorded",
                     "No owner yet. TODO",
                     "Not done, TBD", "No TODO output remains. FIXME", "None of this is written: TODO",
                     "The rest is TODO.", "There is no design, TODO", "Risks (TODO)", "Risks (still TODO) follow here.",
                     "Risks [TODO: ask] follow here."):
            with self.subTest(text=text):
                self.assertEqual(self.judge(body=f"<p>{TEXT}</p><p>{text}</p>"), ["placeholder"])
        for text in ("No TODO or Gate unrecorded output remains.", "None of the pages contains a TODO.",
                     "The pack is without any placeholder output text.",
                     "The check refuses a page with a TODO in it.", "Every open TODO has an owner.",
                     "The check (see above) refuses a TODO in any page."):
            with self.subTest(text=text):
                self.assertEqual(self.judge(body=f"<p>{TEXT}</p><p>{text}</p>"), [])
        for heading, defects in (("Risks TODO", ["placeholder"]), ("Risks (TODO)", ["placeholder"]),
                                 ("What TODO means here", ["placeholder"]), ("No TODO output remains", []), ("Risks", [])):
            with self.subTest(heading=heading):
                self.assertEqual(self.judge(body=f"<h2>{heading}</h2><p>{TEXT}</p>"), defects)

    def test_sound_outputs_are_closed_and_every_defect_opens_the_gap(self):
        rows, pages = sound_outputs()
        self.assertEqual(provenance_problems(measure_provenance(rows, pages)), [])
        self.assertEqual(measure_provenance(rows, pages)["state"], "CLOSED")
        self.assertTrue(provenance_problems(measure_provenance([], {})), "no output proves nothing")
        for name, change in {
            "test owner": {"provenance": rows[0]["provenance"] | {"owner": "FR Test"}},
            "retrospective": {"title": "Brief (retrospective, 2020-01-01)"},
        }.items():
            with self.subTest(name):
                bad = {**rows[0], **change}
                problems = provenance_problems(measure_provenance([bad, rows[1]], {bad["id"]: render(bad), "o2": pages["o2"]}))
                self.assertEqual(len(problems), 1, problems)
                self.assertIn(bad["id"], problems[0], "the output is not named")
        self.assertEqual(output_defects(rows[0], None), ["without page"])
        self.assertEqual(output_defects({}, None), ["without gate", "without commit", "without owner", "without page"])
        page = pages["o1"].replace(f'commit="{"a" * 40}"', 'commit="unrecorded"')
        self.assertIn("unrecorded commit page", output_defects(rows[0], page))

    def test_the_gap_record_is_equal_to_what_is_measured(self):
        rows, pages = sound_outputs()
        closed = measure_provenance(rows, pages)
        rows[0]["title"] += " (retrospective)"
        pages["o2"] = render(rows[1], "")
        opened = measure_provenance(rows, pages)
        self.assertEqual((closed["state"], opened["state"]), ("CLOSED", "OPEN"))
        true = {**gap_record([], opened, "b1"), "owner": "#1"}
        self.assertEqual(true["defects"], {"retrospective": ["o1"], "without text": ["o2"]})
        self.assertEqual(claim_problems(true, [], opened, "b1"), [])
        self.assertEqual(claim_problems(gap_record([], closed, "b1"), [], closed, "b1"), [])
        self.assertEqual(claim_problems({**true, "p1": ["red"]}, ["red"], opened, "b1"), [])
        for name, wrong in {
            "another output": {"defects": {**true["defects"], "retrospective": ["o2"]}},
            "a kind left out": {"defects": {"retrospective": ["o1"]}},
            "a kind too many": {"defects": {**true["defects"], "placeholder": ["o1"]}},
            "a wrong total": {"outputs": 3}, "an older bundle": {"bundle": "b0"}, "a P1 problem": {"p1": ["red"]},
            "no owner": {"owner": "nobody"},
        }.items():
            with self.subTest(name):
                self.assertEqual(len(claim_problems({**true, **wrong}, [], opened, "b1")), 1)
        self.assertEqual(len(claim_problems(true, ["red"], opened, "b1")), 1, "P1 fails and is not recorded")
        new = {**opened, "defects": {**opened["defects"], "a kind nobody foresaw": ["o1"]}}
        self.assertEqual(len(claim_problems(true, [], new, "b1")), 1)
        self.assertTrue(claim_problems(gap_record([], closed, "b1"), [], opened, "b1"), "closed claim, open gap")
        self.assertTrue(claim_problems(true, [], closed, "b1"), "open claim, closed gap")


class ProvenanceTests(PackTestCase):
    def test_every_output_has_its_provenance_and_none_is_retrospective_or_placeholder(self):
        """@verify=DESIGN-PUBLISH.2"""
        for arguments in (["--self-test"], []):
            done = subprocess.run(
                ["node", str(CHECK_OUTPUTS), *arguments], cwd=ROOT, capture_output=True, text=True
            )
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        measured = measure_provenance(*published_outputs())
        problems = provenance_problems(measured)
        print("DESIGN-PUBLISH.2: open: the live outputs were not read")
        print(
            "DESIGN-PUBLISH.2: open: the commit is when the pack was rendered, not who wrote the output or "
            "when; the approval behind a gate was not read"
        )
        print(
            "DESIGN-PUBLISH.2: open: a page counts as retrospective when its title, its heading or a "
            "sentence about itself says so; other wording is not judged"
        )
        report("DESIGN-PUBLISH.2", problems)
        self.assertEqual(problems, [], f"{measured['outputs']} outputs on snapshot {snapshot_name()}")


class StatusRuleTests(unittest.TestCase):
    """The rules of P1, DESIGN-PUBLISH.3 and PROVEN in both directions. No design pack."""

    CLOSED = {"state": "CLOSED", "defects": {}}
    OPEN = {"state": "OPEN", "defects": {"retrospective": ["o1", "o2"]}}
    META = {"reopened_at": "2020-02-01T00:00:00+00:00", "reopen_decision_ref": "d1",
            "reopen_reason": "P2 is incomplete.", "reopen_scope": "P2"}
    BEFORE, AFTER = "2020-01-31T23:59:59Z", "2020-02-01T00:00:01Z"

    def judge(self, status="active", p1=(), measured=None, review=None, published=AFTER, approvals=(), **meta):
        pages = {} if review is None else {"r1": f"<main><h1>Closure review</h1>{review}</main>"}
        reviews = [{"id": name, "published_at": published} for name in pages]
        row = {"status": status, "meta": self.META | meta}
        return status_problems(row, list(p1), measured or self.OPEN, reviews, pages, list(approvals))

    def test_a_row_is_closed_only_when_p1_and_p2_pass(self):
        for status in ("closed", "archived"):
            with self.subTest(status):
                self.assertEqual(self.judge(status, measured=self.CLOSED), [])
                self.assertEqual(self.judge(status), [f"the row is {status} while P2 fails"])
                self.assertEqual(len(self.judge(status, ["red"], self.CLOSED)), 1)
        self.assertIn("P1 and P2", self.judge("closed", ["red"])[0])
        self.assertEqual(len(self.judge("unknown")), 1)

    def test_a_row_with_gaps_is_reopened_with_a_decision_a_reason_and_a_scope(self):
        for status in ("active", "draft", "paused"):
            self.assertEqual(self.judge(status), [])
        self.assertEqual(self.judge(p1=["red"], measured=self.CLOSED), [])
        for field in self.META:
            for empty in ("", " ", None):
                with self.subTest(field=field, empty=empty):
                    self.assertEqual(len(self.judge(**{field: empty})), 1)
        self.assertEqual(len(self.judge(reopened_at="last week")), 1)
        self.assertEqual(self.judge(reopen_reason="", measured=self.CLOSED), [], "no gap is left to govern")

    def test_a_closure_approved_after_the_reopening_is_refused_while_a_gap_is_open(self):
        def approval(gate="closure", created_at=self.AFTER, status="approved", ident="a1"):
            return {"id": ident, "gate": gate, "status": status, "created_at": created_at}

        for gate in ("closure", "projects.close"):
            with self.subTest(gate):
                self.assertEqual(len(self.judge(approvals=[approval(gate)])), 1)
                self.assertEqual(self.judge(approvals=[approval(gate)], measured=self.CLOSED), [])
                self.assertEqual(self.judge(approvals=[approval(gate, self.BEFORE)]), [])
                self.assertEqual(self.judge(approvals=[approval(gate, status="rejected")]), [])
                newer = approval(gate, "2020-02-02T00:00:00Z", "rejected", "a2")
                self.assertEqual(self.judge(approvals=[approval(gate), newer]), [], "only the newest counts")
        self.assertEqual(self.judge(approvals=[approval("charter")]), [])
        # The time of the request counts, as in the engine, not that of the decision.
        old = {**approval(created_at=self.BEFORE), "updated_at": self.AFTER}
        self.assertEqual(self.judge(approvals=[old]), [])

    def test_a_closure_review_that_says_nothing_is_open_is_refused_while_a_gap_is(self):
        head = "<h2>Open items</h2>"
        for body in ("", "<p>None</p>", "<p>None.</p>", "<p>no open items.</p>", "<ul><li>None.</li></ul>",
                     "<!-- to do --><p>None.</p>", "<p>None.</p><h2>Decision</h2><p>Close.</p>"):
            with self.subTest(body=body):
                self.assertEqual(len(self.judge(review=head + body)), 1)
                self.assertEqual(self.judge(review=head + body, published=self.BEFORE), [])
                self.assertEqual(self.judge(review=head + body, measured=self.CLOSED), [])
        for body in ("<p>1. The brief is missing.</p>", "<p>None.</p><p>Except the brief.</p>",
                     "<p>None of the outputs is finished.</p>", "<h3>P2</h3><p>None.</p>"):
            with self.subTest(body=body):
                self.assertEqual(self.judge(review=head + body), [])
        self.assertEqual(self.judge(review="<h2>Decision</h2><p>None.</p>"), [], "it has no such section")

    def test_p1_needs_the_check_its_pass_and_evidence_that_may_count(self):
        self.assertEqual(capability_problems([CHECK_ID], "pass", ["r1"]), [])
        self.assertEqual(len(capability_problems([CHECK_ID], "pass", [])), 1)

    def test_a_closure_review_counts_with_its_section_and_when_it_is_not_false(self):
        def counts(body, published=self.BEFORE, gap=True):
            review = {"id": "r1", "published_at": published}
            return counting_reviews({"meta": self.META}, [review], {"r1": f"<main>{body}</main>"}, gap) == ["r1"]

        none, listed = "<h2>Open items</h2><p>None.</p>", "<h2>Open items</h2><ul><li>The brief.</li></ul>"
        self.assertTrue(counts(none))
        self.assertFalse(counts(none, self.AFTER), "false while a gap of P2 is open")
        self.assertTrue(counts(none, self.AFTER, gap=False))
        self.assertTrue(counts(listed, self.AFTER))
        self.assertTrue(counts("<h2>Open items (two)</h2><p>1. The brief.</p>"), "the engine reads the start")
        for body in ("", "<p>Open items: none.</p>", "<h2>Decision</h2><p>Close.</p>", "<h3>Open items</h3><p>None.</p>",
                     "<h1>Open items</h1><p>None.</p>", "<h2>Open Items</h2><p>None.</p>",
                     "<h2>All Open items</h2><p>None.</p>", "<h2>Remaining items</h2><p>None.</p>"):
            for gap in (True, False):
                with self.subTest(body=body, gap=gap):
                    self.assertFalse(counts(body, gap=gap))
        self.assertEqual(counting_reviews({}, [{"id": "r1"}], {}, False), [], "it has no page")
        self.assertEqual(len(capability_problems([CHECK_ID], "fail", ["r1"])), 1)
        self.assertEqual(len(capability_problems([], "pass", ["r1"])), 1)

    def test_every_gate_check_of_the_manifest_counts_for_the_proof(self):
        checks = load_toml(MANIFEST)["project"]["gate_checks"]
        self.assertIn(f"{KEY}-scenario-proof", checks)
        self.assertIn(f"{KEY}-scope-coverage", checks)
        green = {name: {"result": "pass"} for name in checks}
        self.assertEqual(proof_problems(checks, green, self.CLOSED, [], "red"), [])
        self.assertEqual(proof_problems(checks, green, self.CLOSED, [], "green"), [])
        for name in checks:
            for result in ("fail", "open", None):
                with self.subTest(name=name, result=result):
                    rows = {k: v for k, v in green.items() if k != name}
                    if result:
                        rows[name] = {"result": result}
                    problems = proof_problems(checks, rows, self.CLOSED, [], "red")
                    self.assertEqual(len(problems), 1)
                    self.assertTrue(problems[0].startswith(f"{name}: "), problems)
        self.assertEqual(len(proof_problems(checks, green, self.OPEN, [], "red")), 1)
        self.assertEqual(len(proof_problems(checks, green, self.CLOSED, ["false status"], "red")), 1)
        self.assertEqual(len(proof_problems(checks, green, self.OPEN, [], "green")), 2)
        self.assertTrue(proof_problems([], {}, self.CLOSED, [], "red"))

    def test_a_green_status_says_that_the_project_is_not_finished(self):
        self.assertIn("not mean that the project is finished: 3 gaps", not_finished(["red"], self.OPEN))
        self.assertEqual(not_finished([], self.CLOSED), "")

    def test_the_default_run_is_what_the_manifest_says_and_not_the_proof_itself(self):
        rows = [r for r in load_toml(MANIFEST)["check"] if r["id"] == f"{KEY}-scenario-proof"]
        self.assertEqual(rows[0]["command"], f"bash {PROOF}")
        listed = subprocess.run(
            ["bash", PROOF, "--list"], cwd=ROOT, capture_output=True, text=True, check=True
        )
        self.assertEqual(listed.stdout.split(), list(DESIGN_PUBLISH_SCENARIOS))
        self.assertIn(f"({KEY}.1-{KEY}.3)", rows[0]["description"], "the manifest names other scenarios")


class ProjectProofTests(PackTestCase):
    def test_the_project_is_proven(self):
        """@verify=DESIGN-PUBLISH-PROVEN"""
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        outputs, pages = published_outputs()
        measured = measure_provenance(outputs, pages)
        problems = proof_problems(
            load_toml(MANIFEST)["project"]["gate_checks"],
            measured_checks(receipt),
            measured,
            status_and_record_problems(outputs, pages, measured_capability(outputs, pages, measured), measured),
            receipt["verdict"],
        )
        report("DESIGN-PUBLISH-PROVEN", problems)
        self.assertEqual(problems, [], f"DESIGN-PUBLISH is not proven on snapshot {snapshot_name()}")


class StatusTruthTests(PackTestCase):
    def test_the_status_is_closed_only_when_proven_and_open_with_its_gaps_recorded(self):
        """@verify=DESIGN-PUBLISH.3"""
        row = snapshot_row()
        outputs, pages = published_outputs()
        measured = measure_provenance(outputs, pages)
        p1 = measured_capability(outputs, pages, measured)
        problems = status_and_record_problems(outputs, pages, p1, measured)
        report("DESIGN-PUBLISH.3", problems)
        print(
            f"DESIGN-PUBLISH.3: status {row['status']}, version {row['version']}; "
            f"P1 {'fails' if p1 else 'passes'} on the snapshot, P2 is {measured['state']}"
        )
        words = " ".join(str((row.get("meta") or {}).get("reopen_reason") or "").split())
        print(f"DESIGN-PUBLISH.3: not judged: the row's own words, which may be out of date: {words[:300]}")
        print("DESIGN-PUBLISH.3: open: this is the snapshot's row, not a live projects.get read")
        if not_finished(p1, measured):
            print(f"DESIGN-PUBLISH.3: {not_finished(p1, measured)}")
        manifest = load_toml(MANIFEST)
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        if measured["state"] == "OPEN":
            for check in manifest.get("check", []):
                text = (str(check.get("id")) + " " + str(check.get("description"))).lower()
                self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")
        self.assertEqual(problems, [])

    def test_the_reopening_is_on_record(self):
        readback = json.loads(LIVE.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual((row.get("id"), row.get("key")), (PROJECT_ID, KEY))
        meta = row.get("meta") or {}
        for field in ("reopen_reason", "reopen_scope", "reopen_cost", "reopened_at"):
            self.assertTrue(meta.get(field), field)
        self.assertEqual(meta.get("reopen_decision_ref"), "01a2757d-b30b-7256-990c-b6bed029befa")
        self.assertIn("projects.reopen", REOPEN.read_text(encoding="utf-8"))
        self.assertIn("projects.reopen", STATUS_REOPEN.read_text(encoding="utf-8"))
        repair = REVIEW_REPAIR.read_text(encoding="utf-8")
        self.assertIn("01a28000-7164-7445-8fb6-4b981f2125eb", repair)
        self.assertIn("01a2757d-b30b-7256-990c-b6bed029befa", repair)

    def test_a_package_acceptance_needs_a_merged_pr_and_a_passing_receipt(self):
        # ADR 0043 acceptance: a work_package_acceptance/v1 record for each DESIGN-PUBLISH work
        # package is admitted only with a merged PR that names it, that PR's merge SHA and a
        # passing receipt for every DESIGN-PUBLISH scenario at that SHA; a failed or stale
        # receipt is refused.
        lineage = load_by_path(
            "work_package_lineage", ROOT / "scripts" / "ci" / "work_package_lineage.py"
        )
        plan = json.loads(PLAN.read_text(encoding="utf-8"))
        open_record = copy.deepcopy(plan)
        for node in open_record.get("wbs_nodes") or []:
            if isinstance(node, dict) and node.get("kind") == "work_package":
                node["status"] = "open"
        merge_sha = "a" * 40
        scenarios = "\n".join(
            f"  @verify={sid}\n  Scenario: s{sid}\n    Given a\n    When b\n    Then c"
            for sid in DESIGN_PUBLISH_SCENARIOS
        )
        for wp_id, expected in DESIGN_PUBLISH_WORK_PACKAGES.items():
            anchor = expected["anchor"]
            pr_body = (
                f"Closes #{anchor}\n\n## Acceptance criteria\n\n```gherkin\nFeature: f\n"
                + scenarios
                + "\n```\n"
            )
            pr = {
                "number": anchor,
                "state": "MERGED",
                "merged_at": "2026-12-28T00:00:00Z",
                "merge_commit_sha": merge_sha,
                "labels": [f"wp:{wp_id}"],
                "head_ref": f"wp/DESIGN-PUBLISH-{wp_id[:8]}-delivery",
                "body": pr_body,
            }
            acceptance = {
                "work_package_id": wp_id,
                "status": "accepted",
                "evidence": {
                    "pr_number": anchor,
                    "merge_sha": merge_sha,
                    "scenarios": {
                        sid: {"result": "pass", "sha": merge_sha}
                        for sid in DESIGN_PUBLISH_SCENARIOS
                    },
                },
            }
            verdict = lineage.acceptance_verdict(open_record, acceptance, [pr], None)
            self.assertTrue(verdict["ready"], (wp_id, verdict["gaps"]))
            failed = copy.deepcopy(acceptance)
            failed["evidence"]["scenarios"]["DESIGN-PUBLISH.2"]["result"] = "fail"
            self.assertFalse(
                lineage.acceptance_verdict(open_record, failed, [pr], None)["ready"], wp_id
            )
            stale = copy.deepcopy(acceptance)
            stale["evidence"]["scenarios"]["DESIGN-PUBLISH.3"]["sha"] = "b" * 40
            self.assertFalse(
                lineage.acceptance_verdict(open_record, stale, [pr], None)["ready"], wp_id
            )
            unmerged = dict(pr, state="OPEN", merged_at=None)
            self.assertFalse(
                lineage.acceptance_verdict(open_record, acceptance, [unmerged], None)["ready"],
                wp_id,
            )


if __name__ == "__main__":
    if sys.argv[1:] == ["--gap-record"]:
        ensure_design_pack()
        snapshot_name()
        OUTPUTS, PAGES = published_outputs()
        MEASURED = measure_provenance(OUTPUTS, PAGES)
        print(json.dumps(gap_record(measured_capability(OUTPUTS, PAGES, MEASURED), MEASURED, pinned_bundle()), indent=2))
        sys.exit(0)
    unittest.main(verbosity=2)
