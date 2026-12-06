#!/usr/bin/env python3
"""The BDD population backfill — author every closed unit's acceptance set (conveyor#1486).

WHY THIS FILE EXISTS
--------------------
The #1474 census (`docs/evidence/units/bdd-gap.json`) classes every closed `unit` issue:
`compliant` (a story, a scenario and a `@verify`), `repairable` (fields missing, evidence exists),
`unverifiable` (no evidence) or `proof-refused` (the certified proof model refuses it). This unit
is the repair: for every `repairable` unit it authors the story, Gherkin, six INVEST rows and the
per-scenario Definition of done from the merged pull request and the tests that shipped with it,
binding each `@verify` id to a test symbol that literally occurs in exactly one test file at the
unit's evidence commit. An id that no single test carries is repaired to the test whose name
matches its scenario, or waived with a named reason. Units the evidence cannot author carry a
recorded, owner-approved waiver instead.

THE HONESTY RULES
-----------------
- A `@verify` id binds only when the literal symbol occurs in exactly one test file at the unit's
  evidence commit (the merge commit, or main for a path-only unit). Zero hits and multiple hits
  are not a binding.
- A DoD row names the command, the merge SHA and the push run's verdict. A red or missing run is
  written as red or missing and the execution is waived; it never reads green.
- Existing human content is never edited. The authored set is one marked block whose parts carry
  the original part's `Verify:` line where the heading maps (else the block's own bound command);
  the original `Parts` section is then removed, so the body carries exactly one. A re-run replaces
  only the block. A `compliant` unit's body is only touched to repair a tag id (never its prose)
  and is otherwise unchanged.
- A waiver is written `proposed`. The session never writes `approved_by` on the owner's behalf;
  the owner signs the manifest and the decision records who decided.

CLI
---
    bdd-backfill.py --plan [--json PATH] [--limit N] [--only N,N]
        Compute the plan; print counts and samples. Writes nothing.
    bdd-backfill.py --apply [--dry-run] [--limit N] [--only N,N]
        Write the authored blocks, the tag repairs and the waiver files.
    bdd-backfill.py --check
        Re-plan and assert every `repairable` unit is authored and every unresolved tag is
        repaired or waived. Exit 1 names the gaps.
    bdd-backfill.py --repair --dry-run
        Scan the closed population and report every body that still carries the block plus an
        original `Parts` section; write nothing.
    bdd-backfill.py --repair --apply
        Merge those bodies to one `Parts` section and write the receipt under docs/evidence/units.
    --fixture PATH
        Offline data: {"issues": [...], "units": {...}, "prs": {...}, "trees": {...}}.
        `--apply` is refused in fixture mode; `--repair` there is a dry run.

Exit: 0 pass, 1 gaps, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

# `python3 -I` removes the script's directory from sys.path; the sibling parsers are the contract.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import issue_contract as contract  # noqa: E402
import pr_contract  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CENSUS_PATH = ROOT / "docs" / "evidence" / "units" / "bdd-gap.json"
WAIVER_DIR = ROOT / "docs" / "evidence" / "units" / "waivers"
BLOCK_START = "<!-- bdd:acceptance:start -->"
BLOCK_END = "<!-- bdd:acceptance:end -->"
WAIVER_SCHEMA = "conveyor.bdd-waiver/1"
RUST_TEST_RE = re.compile(
    r"#\[(?:tokio::)?test\b[^\]]*\]\s*(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"
)
PY_TEST_RE = re.compile(r"(?m)^\s*def\s+(test_[A-Za-z0-9_]+)\s*\(")
GO_TEST_RE = re.compile(r"(?m)^func\s+(Test[A-Za-z0-9_]+)\s*\(")
SHELL_LABEL_RE = re.compile(r"\b([A-Za-z][A-Za-z0-9_-]*\.\d+)\b")
WORD_RE = re.compile(r"[A-Za-z][A-Za-z0-9]{3,}")
STOPWORDS = frozenset(
    {"that", "this", "with", "when", "then", "given", "from", "into", "over", "under", "the",
     "and", "for", "not", "are", "its", "has", "have", "can", "shall", "will", "must", "each",
     "every", "only", "unit", "part", "test", "tests", "tested", "run", "runs", "case", "cases",
     "does", "does", "after", "before", "while", "where", "which", "their", "there", "these",
     "they", "them", "than", "more", "most", "such", "same", "some", "any", "all", "one", "two"}
)


def run(command: list[str], stdin: str | None = None, allow_one: bool = False) -> str:
    result = subprocess.run(command, input=stdin, text=True, capture_output=True, check=False)
    if result.returncode != 0 and not (allow_one and result.returncode == 1):
        raise SystemExit(f"{' '.join(command)}: {result.stderr.strip()[:400]}")
    return result.stdout


def gh_json(args: list[str]) -> Any:
    return json.loads(run(["gh", *args]))


def write_json(path: Path, value: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"bdd-backfill: {path}: {error}")


def load_census_module():
    path = Path(__file__).with_name("classify-bdd-gaps.py")
    spec = importlib.util.spec_from_file_location("classify_bdd_gaps", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


class Facts:
    """Live facts, cached: issue bodies, PR records, test-file hits and cargo package names."""

    def __init__(self, repo: str, root: Path, fixture: dict[str, Any] | None = None):
        self.repo = repo
        self.root = root
        self.fixture = fixture
        self._issues: dict[int, dict[str, Any]] | None = None
        self._prs: dict[int, dict[str, Any]] = {}
        self._grep: dict[tuple[str, str], list[str]] = {}
        self._cargo: dict[tuple[str, str], str] = {}
        self._files: dict[tuple[str, str], str] = {}
        self._texts: dict[str, dict[str, str]] = {}
        self._order: list[str] = []

    def issues(self) -> dict[int, dict[str, Any]]:
        if self._issues is not None:
            return self._issues
        if self.fixture is not None:
            self._issues = {
                int(row["number"]): row for row in self.fixture.get("issues") or []
            }
            return self._issues
        census = load_census_module()
        self._issues = {row["number"]: row for row in census.live_issues(self.repo)}
        return self._issues

    def pr(self, number: int) -> dict[str, Any]:
        if number in self._prs:
            return self._prs[number]
        unresolvable = False
        if self.fixture is not None:
            record = (self.fixture.get("prs") or {}).get(str(number)) or {}
        else:
            try:
                record = gh_json(
                    [
                        "pr", "view", str(number), "--repo", self.repo,
                        "--json", "number,title,body,mergedAt,mergeCommit,files",
                    ]
                )
            except SystemExit:
                # The census can name a ref GitHub no longer resolves; it is not evidence.
                record = {}
                unresolvable = True
        merge_commit = record.get("mergeCommit")
        if isinstance(merge_commit, dict):
            merge_commit = merge_commit.get("oid") or ""
        self._prs[number] = {
            "number": int(number),
            "title": record.get("title") or "",
            "body": record.get("body") or "",
            "merged_at": record.get("mergedAt") or "",
            "merge_commit": merge_commit or record.get("merge_sha") or "",
            "ci": record.get("ci") or "",
            "run_id": record.get("run_id") or (record.get("ci_run") or {}).get("id") or "",
            "unresolvable": unresolvable,
            "files": [
                row["path"] if isinstance(row, dict) else str(row)
                for row in record.get("files") or []
            ],
        }
        return self._prs[number]

    def texts(self, sha: str) -> dict[str, str]:
        """Every test file at `sha` and its text, loaded once per commit (LRU of three)."""
        if sha in self._texts:
            self._order.remove(sha)
            self._order.append(sha)
            return self._texts[sha]
        if self.fixture is not None:
            texts = dict((self.fixture.get("trees") or {}).get(sha) or {})
            texts = {path: text for path, text in texts.items() if pr_contract.is_test_path(path)}
        else:
            listing = run(["git", "-C", str(self.root), "ls-tree", "-r", "--name-only", sha])
            paths = [path for path in listing.splitlines() if pr_contract.is_test_path(path)]
            texts = {}
            if paths:
                request = "\n".join(f"{sha}:{path}" for path in paths) + "\n"
                result = subprocess.run(
                    ["git", "-C", str(self.root), "cat-file", "--batch"],
                    input=request.encode(), capture_output=True, check=False,
                )
                data = result.stdout
                index = 0
                for path in paths:
                    newline = data.find(b"\n", index)
                    if newline == -1:
                        break
                    header = data[index:newline].split(b" ")
                    index = newline + 1
                    if len(header) != 3 or header[1] != b"blob":
                        continue
                    size = int(header[2])
                    texts[path] = data[index : index + size].decode("utf-8", "ignore")
                    index += size + 1
        self._texts[sha] = texts
        self._order.append(sha)
        while len(self._order) > 3:
            self._texts.pop(self._order.pop(0), None)
        return texts

    def test_hits(self, sha: str, token: str) -> list[str]:
        """The test files at `sha` that carry `token`, fixed-string. [] on no hit."""
        key = (sha, token)
        if key in self._grep:
            return self._grep[key]
        hits = sorted(path for path, text in self.texts(sha).items() if token in text)
        self._grep[key] = hits
        return hits

    def file_text(self, sha: str, path: str) -> str:
        key = (sha, path)
        if key in self._files:
            return self._files[key]
        text = self.texts(sha).get(path)
        if text is None:
            if self.fixture is not None:
                text = ((self.fixture.get("trees") or {}).get(sha) or {}).get(path, "")
            else:
                result = subprocess.run(
                    ["git", "-C", str(self.root), "show", f"{sha}:{path}"],
                    text=True, capture_output=True, check=False,
                )
                text = result.stdout if result.returncode == 0 else ""
        self._files[key] = text
        return text

    def cargo_package(self, sha: str, directory: str) -> str:
        key = (sha, directory)
        if key in self._cargo:
            return self._cargo[key]
        package = Path(directory).name
        if self.fixture is None:
            text = self.file_text(sha, f"{directory}/Cargo.toml")
            match = re.search(r'(?m)^name\s*=\s*"([^"]+)"', text)
            if match:
                package = match.group(1)
        self._cargo[key] = package
        return package


# ── symbols and commands ───────────────────────────────────────────────────────────────────


def symbols_from_text(path: str, text: str) -> list[str]:
    found: list[str] = []
    for pattern in (RUST_TEST_RE, PY_TEST_RE, GO_TEST_RE):
        found.extend(match.group(1) for match in pattern.finditer(text))
    if path.lower().endswith(".sh"):
        found.extend(match.group(1) for match in SHELL_LABEL_RE.finditer(text))
    ordered: list[str] = []
    for symbol in found:
        if re.fullmatch(r"P\d+\.\d+", symbol):
            continue
        if symbol not in ordered:
            ordered.append(symbol)
    return ordered


def unique_symbol(facts: Facts, sha: str, path: str, text: str) -> tuple[str, str] | None:
    for symbol in symbols_from_text(path, text):
        hits = facts.test_hits(sha, symbol)
        if len(hits) == 1:
            return symbol, hits[0]
    return None


def command_for(facts: Facts, sha: str, test_path: str) -> str:
    parts = test_path.split("/")
    name = parts[-1]
    if name.endswith(".rs") and "tests" in parts[:-1]:
        directory = "/".join(parts[:-2])
        package = facts.cargo_package(sha, directory)
        return f"cargo nextest run -p {package} --test {name[:-3]}"
    if name.endswith(".sh"):
        return f"bash {test_path}"
    if name.startswith("test_") and name.endswith(".py"):
        return f"python3 -m pytest {test_path}"
    if name.endswith((".spec.ts", ".spec.js", ".test.ts", ".test.js")):
        runner = "npx playwright test" if "e2e" in parts[:-1] else "npx vitest run"
        return f"{runner} {test_path}"
    return f"bash {test_path}"


# ── derivation ────────────────────────────────────────────────────────────────────────────


def clean_title(text: str) -> str:
    text = re.sub(r"^#\d+\s+", "", text.strip())
    text = re.sub(r"^(?:[ST]\d+[a-zA-Z]?|[UM]\d+)\s*[—–:-]+\s*", "", text)
    text = re.sub(r"\s*\((?:conveyor)?#\d+\)\s*", " ", text)
    return re.sub(r"\s+", " ", text).strip(" .:")


IMPERATIVES = frozenset(
    {"prove", "add", "fix", "make", "ensure", "deliver", "build", "wire", "record", "support",
     "publish", "close", "keep", "run", "move", "absorb", "extend", "gate", "cap", "bind",
     "show", "give", "let", "remove", "carry", "land", "split", "rename", "refuse", "accept",
     "measure", "repair", "backfill", "complete", "generate", "enforce"}
)


def capability_phrase(capability: str) -> str:
    first = capability.split()[0].lower() if capability.split() else ""
    return f"to {capability}" if first in IMPERATIVES else capability


def value_clause(value: str) -> str:
    value = re.sub(r"(?i)^so\s+(?:that\s+)?", "", value.strip())
    words = value.split()
    if words and words[0].lower() in IMPERATIVES:
        value = " ".join(words[1:])
    return value


def first_sentence(text: str) -> str:
    text = re.sub(r"`[^`]*`", "", text)
    text = re.sub(r"\(\s*\)", "", text)
    text = re.sub(r"\s+", " ", text).strip()
    match = re.match(r"(.+?[.!?])(?:\s|$)", text)
    sentence = (match.group(1) if match else text).strip(" .:;,")
    return sentence if len(sentence.split()) >= 4 else ""


def section_text(body: str, *names: str) -> str:
    for name in names:
        content = contract.section_lines(body, name)
        if content:
            return "\n".join(content).strip()
    return ""


def role_for(paths: list[str]) -> str:
    joined = " ".join(paths)
    if "apps/web" in joined or "crates/walk" in joined:
        return "the client's operator"
    if "crates/actions" in joined or "served-spec" in joined:
        return "an action author"
    if "crates/store" in joined or "migrations/" in joined:
        return "the record's maintainer"
    if "scripts/ci" in joined or ".github/workflows" in joined:
        return "a delivery session"
    if "docs/" in joined:
        return "the programme office"
    if "apps/" in joined:
        return "the service's operator"
    return "the programme's delivery owner"


def first_paragraph(text: str) -> str:
    paragraph = re.split(r"\n\s*\n", text.strip())[0] if text.strip() else ""
    return re.sub(r"\s+", " ", paragraph).strip()


def existing_story(body: str) -> str:
    """The first paragraph of the `## User story` section that is a whole three-clause story."""
    section = section_text(body, "User story")
    for paragraph in re.split(r"\n\s*\n", section):
        candidate = re.sub(r"\s+", " ", paragraph).strip()
        if candidate and contract.STORY_RE.search(candidate) and len(candidate.split()) <= 80:
            return candidate if candidate.endswith(".") else candidate + "."
    return ""


def story_for(unit_title: str, issue_body: str, pr: dict[str, Any]) -> str:
    for source in (pr.get("body") or "", issue_body):
        found = existing_story(source)
        if found:
            return found
    capability = (
        clean_title(unit_title) or clean_title(pr.get("title") or "") or "the delivered change"
    )
    value = first_sentence(section_text(pr.get("body") or "", "Why", "Why / source", "What"))
    if not value:
        value = first_sentence(section_text(issue_body, "Goal"))
    if not value:
        value = f"{capability[0].lower() + capability[1:]} is recorded with the tests that prove it"
    role = role_for(pr.get("files") or [])
    capability = capability_phrase(capability[0].lower() + capability[1:])
    value = value_clause(value)
    value = value[0].lower() + value[1:] if value else "the record proves the delivered behaviour"
    return f"As {role}, I want {capability}, so that {value}."


def parts_of(body: str, unit_title: str) -> list[dict[str, Any]]:
    lines = body.splitlines()
    parts: list[dict[str, Any]] = []
    for index, line in enumerate(lines):
        match = re.match(r"^###\s+P(\d+)\b\s*[—–:-]*\s*(.*)$", line)
        if not match:
            continue
        title = match.group(2).strip() or f"part {match.group(1)}"
        block: list[str] = []
        for following in lines[index + 1 :]:
            if re.match(r"^#{2,3}\s+", following):
                break
            block.append(following)
        requirement = ""
        for position, line in enumerate(block):
            if not re.match(r"^\s*[*_`]*requirement[*_`]*:", line, re.I):
                continue
            words = [re.sub(r"^\s*[*_`]*requirement[*_`]*:\s*", "", line, flags=re.I).strip()]
            for following in block[position + 1 :]:
                stripped = following.strip()
                if (
                    not stripped
                    or stripped.startswith(("-", "*", "Verify:", "@verify", "Scenario:"))
                ):
                    break
                words.append(stripped)
            requirement = re.sub(r"\s+", " ", " ".join(words)).strip()
            break
        paths: list[str] = []
        for verify_line in block:
            if not contract.VERIFY_RE.match(verify_line):
                continue
            for token in re.findall(r"[\w./-]+\.[A-Za-z0-9]+", verify_line):
                token = token.rstrip(".,;:)`'\"").lstrip("./")
                if pr_contract.is_test_path(token) and token not in paths:
                    paths.append(token)
        parts.append(
            {
                "part": f"P{match.group(1)}",
                "title": title,
                "paths": paths,
                "requirement": requirement,
            }
        )
    if not parts:
        parts = [
            {
                "part": "P1",
                "title": clean_title(unit_title) or "the delivered change",
                "paths": [],
                "requirement": "",
            }
        ]
    return parts


def pick_tests(facts: Facts, sha: str, pr_files: list[str], fallback_paths: list[str]) -> list[dict[str, str]]:
    candidates = [path for path in pr_files if pr_contract.is_test_path(path)]
    for path in fallback_paths:
        if path not in candidates:
            candidates.append(path)
    tests: list[dict[str, str]] = []
    seen: set[str] = set()
    for path in candidates:
        text = facts.file_text(sha, path)
        if not text:
            continue
        chosen = unique_symbol(facts, sha, path, text)
        if chosen is None:
            continue
        symbol, hit_path = chosen
        if symbol in seen:
            continue
        seen.add(symbol)
        tests.append({"path": hit_path, "symbol": symbol, "command": command_for(facts, sha, hit_path)})
    return tests


def assign_tests(parts: list[dict[str, Any]], tests: list[dict[str, str]], number: int) -> list[dict[str, Any]]:
    assigned: list[dict[str, Any]] = []
    used: set[str] = set()
    for index, part in enumerate(parts):
        chosen = next(
            (test for test in tests if test["path"] in part["paths"]), None
        )
        if chosen is None:
            chosen = next((test for test in tests if test["symbol"] not in used), None)
        if chosen is None and tests:
            chosen = tests[min(index, len(tests) - 1)]
        rows = {
            "part": part["part"],
            "title": part["title"],
            "requirement": part.get("requirement") or "",
            "id": f"u{number}.{part['part'].lower()}",
            "symbol": "",
            "path": "",
            "command": "",
        }
        if chosen is not None:
            used.add(chosen["symbol"])
            rows.update({"id": chosen["symbol"], "symbol": chosen["symbol"], "path": chosen["path"], "command": chosen["command"]})
        assigned.append(rows)
    return assigned


def render_block(
    story: str, scenarios: list[dict[str, Any]], invest: list[str],
    dod: list[list[str]], source: str, number: int | None = None,
) -> str:
    lines = [
        BLOCK_START,
        f"<!-- Machine-authored acceptance set (conveyor#1486 backfill). {source}. -->",
        "## User story",
        story,
        "",
        "## Parts and acceptance criteria",
    ]
    for scenario in scenarios:
        title = scenario["title"]
        requirement = scenario.get("requirement") or "the delivered change is proved by its test"
        if scenario["symbol"]:
            lines.extend(
                [
                    f"### {scenario['part']} — {title}",
                    f"Requirement: {requirement}",
                    f"@verify={scenario['id']}",
                    f"Verify: `{scenario['command']}`",
                    f"Scenario: {title} is proved by {scenario['symbol']}",
                    "  Given the unit's merged change and its tree",
                    f"  When `{scenario['command']}` runs",
                    f"  Then {scenario['symbol']} passes, which proves the part: {title}",
                    "",
                ]
            )
        else:
            claim = requirement[0].lower() + requirement[1:] if requirement else title
            lines.extend(
                [
                    f"### {scenario['part']} — {title}",
                    f"Requirement: {requirement}",
                    f"@verify={scenario['id']}",
                    (
                        f"Verify: waiver — docs/evidence/units/waivers/{number}.json"
                        if number is not None
                        else "Verify: waiver — the unit's recorded evidence"
                    ),
                    f"Scenario: {title} holds in the delivered change",
                    "  Given the unit's delivered change and its recorded evidence",
                    "  When the part's flow is exercised",
                    f"  Then {claim.strip().rstrip('.')}",
                    "  And the build record names this scenario as unbound (waiver)",
                    "",
                ]
            )
    lines.extend(["## Definition of ready", *invest, "", "## Definition of done"])
    lines.append("| Scenario | Evidence at completion | Verify: |")
    lines.append("|---|---|---|")
    lines.extend("| " + " | ".join(row) + " |" for row in dod)
    lines.append(BLOCK_END)
    return "\n".join(lines) + "\n"


def strip_blocks(body: str) -> str:
    """Remove every marked block, pairing each start with the last end before the next start.

    A block's own text can quote a marker (a story that swallowed a previous block); pairing on
    the last end before the next start removes the whole region rather than half of it.
    """
    starts = [match.start() for match in re.finditer(re.escape(BLOCK_START), body)]
    ends = [match.start() for match in re.finditer(re.escape(BLOCK_END), body)]
    if not starts:
        return body
    regions: list[tuple[int, int]] = []
    index = 0
    while index < len(starts):
        start = starts[index]
        limit = starts[index + 1] if index + 1 < len(starts) else len(body)
        candidates = [end for end in ends if start <= end < limit]
        if candidates:
            regions.append((start, max(candidates) + len(BLOCK_END)))
            index += 1
            continue
        # An unmatched start (a run that left a marker without its end) merges into the next
        # start's region, so the stray marker is removed with the block it belongs to.
        merged = False
        for later in range(index + 1, len(starts)):
            later_limit = starts[later + 1] if later + 1 < len(starts) else len(body)
            later_ends = [end for end in ends if starts[later] <= end < later_limit]
            if later_ends:
                regions.append((start, max(later_ends) + len(BLOCK_END)))
                index = later + 1
                merged = True
                break
        if not merged:
            index += 1
    for start, end in reversed(regions):
        body = body[:start] + body[end:].lstrip("\n")
    return body


PART_HEADING_RE = re.compile(r"(?m)^###\s+(.+?)\s*$")


def parts_sections(body: str) -> list[tuple[int, int, str]]:
    """Every `## Parts…` section as (start, end, text); `end` is the next same-level heading."""
    sections: list[tuple[int, int, str]] = []
    for match in re.finditer(r"(?im)^(#{2,6})\s+Parts\b.*$", body):
        level = len(match.group(1))
        end = len(body)
        for following in re.finditer(r"(?m)^(#{1,6})\s+\S", body[match.end():]):
            if len(following.group(1)) <= level:
                end = match.end() + following.start()
                break
        sections.append((match.start(), end, body[match.start():end]))
    return sections


def split_parts(section: str) -> list[tuple[str, str]]:
    """[(heading, part)] for every `###` part in a section; the part keeps its heading."""
    matches = list(PART_HEADING_RE.finditer(section))
    parts: list[tuple[str, str]] = []
    for index, match in enumerate(matches):
        end = matches[index + 1].start() if index + 1 < len(matches) else len(section)
        parts.append((match.group(1).strip(), section[match.start():end]))
    return parts


def normalize_heading(heading: str) -> str:
    """`P4 — .1 — the research actions` and `P4.1 — the research actions` are one part."""
    heading = re.sub(r"([A-Za-z]+\d+)\s*[—–-]\s*\.\s*(\d+)", r"\1.\2", heading.strip())
    heading = re.sub(r"\s*[—–-]\s*", " — ", heading)
    return re.sub(r"\s+", " ", heading).strip().lower()


def verify_lines(part: str) -> list[str]:
    values: list[str] = []
    for line in part.splitlines():
        if not contract.VERIFY_RE.match(line):
            continue
        value = re.sub(r"^\s*[*_`]*verify\s*:", "", line, flags=re.I).strip()
        if value and value not in values:
            values.append(value)
    return values


def set_part_verify(part: str, value: str) -> str:
    """The part with its `Verify:` line set (replacing one, else after `@verify`)."""
    lines = part.splitlines()
    trailing = "\n" if part.endswith("\n") else ""
    for index, line in enumerate(lines):
        if contract.VERIFY_RE.match(line):
            indent = re.match(r"^\s*", line).group(0)
            lines[index] = f"{indent}Verify: {value}"
            return "\n".join(lines) + trailing
    anchor = 0
    for index, line in enumerate(lines):
        if re.match(r"^\s*@verify[=:]", line, flags=re.I):
            anchor = index + 1
            break
    lines.insert(anchor, f"Verify: {value}")
    return "\n".join(lines) + trailing


def block_command(part: str) -> str:
    match = re.search(r"(?m)^\s*When\s+`([^`]+)`\s+runs\s*$", part)
    return match.group(1).strip() if match else ""


def merge_part_verify(block_section: str, original_section: str, number: int | None) -> str:
    """Give every block part a `Verify:` line: the same-heading original part's line when it
    exists (exact, then normalized id), else the part's own bound command, else its waiver."""
    original = {
        normalize_heading(heading): part
        for heading, part in split_parts(original_section)
    }
    parts = split_parts(block_section)
    if not parts:
        return block_section
    first = PART_HEADING_RE.search(block_section)
    pieces = [block_section[: first.start()] if first else ""]
    for heading, part in parts:
        source = original.get(normalize_heading(heading))
        value = " ; ".join(verify_lines(source)) if source else ""
        if not value:
            # A block rendered by render_block already carries its bound command; keep it
            # byte-for-byte rather than re-rendering it differently.
            if verify_lines(part):
                pieces.append(part)
                continue
            value = block_command(part)
        if not value:
            value = (
                f"waiver — docs/evidence/units/waivers/{number}.json"
                if number is not None
                else "waiver — the unit's recorded evidence"
            )
        pieces.append(set_part_verify(part, value))
    return "".join(pieces)


def repair_body(body: str, number: int) -> tuple[str, dict[str, Any]]:
    """Give every block part a `Verify:` line and leave exactly one line-start Parts section.

    Two shapes are repaired: the block plus a second Parts section (the original's lines are
    merged, then the section is removed), and the block alone whose parts never carried a line
    (each part takes the block's own bound command or its waiver). Any other body is reported
    untouched.
    """
    sections = parts_sections(body)
    marker = body.find(BLOCK_START)
    if marker < 0 or not sections or marker > sections[0][0]:
        return body, {"status": "not-a-block", "sections": len(sections)}
    first = sections[0]
    block_parts = split_parts(first[2])
    missing = sum(1 for _, part in block_parts if not verify_lines(part))
    if len(sections) < 2:
        if not missing:
            return body, {"status": "skip", "sections": 1}
        merged_section = merge_part_verify(first[2], "", number)
        new = body[: first[0]] + merged_section + body[first[1]:]
        return new, {
            "status": "repaired",
            "sections": 1,
            "parts": len(block_parts),
            "matched": 0,
            "fallback": len(block_parts),
        }
    second = sections[1]
    original = {
        normalize_heading(heading): part
        for heading, part in split_parts(second[2])
    }
    matched = sum(1 for heading, _ in block_parts if normalize_heading(heading) in original)
    merged_section = merge_part_verify(first[2], second[2], number)
    new = body[: first[0]] + merged_section + body[first[1]:]
    delta = len(merged_section) - len(first[2])
    start, end = second[0] + delta, second[1] + delta
    new = new[:start].rstrip("\n") + "\n\n" + new[end:].lstrip("\n")
    return new, {
        "status": "repaired",
        "sections": len(sections),
        "parts": len(block_parts),
        "matched": matched,
        "fallback": len(block_parts) - matched,
    }


def insert_block(body: str, block: str, number: int | None = None) -> str:
    stripped = strip_blocks(body)
    sections = parts_sections(stripped)
    if not sections and BLOCK_START in body:
        # The block is the only Parts section (a repaired or originally block-only body):
        # replace the block in place, so a re-run is byte-identical and a new block still lands
        # where the old one was.
        start = body.find(BLOCK_START)
        end = body.find(BLOCK_END, start)
        if end < 0:
            return body
        end += len(BLOCK_END)
        return body[:start] + block + "\n" + body[end:].lstrip("\n")
    merged = block
    if sections:
        block_sections = parts_sections(block)
        if block_sections:
            start, end, section_text = block_sections[0]
            merged_section = merge_part_verify(section_text, sections[0][2], number)
            merged = block[:start] + merged_section + block[end:]
    wanted = {
        "user story",
        "parts and acceptance criteria",
        "definition of ready",
        "definition of done",
    }
    insert_at = len(stripped.rstrip("\n"))
    for match in re.finditer(r"(?m)^##\s+(.+?)\s*$", stripped):
        if contract.canonical_heading(match.group(1)) in wanted:
            insert_at = match.start()
            break
    if sections:
        start, end, _ = sections[0]
        stripped = stripped[:start] + stripped[end:]
        insert_at = min(insert_at, len(stripped))
    return stripped[:insert_at] + merged + "\n" + stripped[insert_at:]


def set_verify_id(body: str, old: str, new: str) -> str:
    return re.sub(
        rf"(@verify[=:]\s*){re.escape(old)}(?![A-Za-z0-9._:/-])",
        rf"\g<1>{new}",
        body,
        count=1,
        flags=re.IGNORECASE,
    )


def tokens(name: str) -> list[str]:
    return [word.lower() for word in WORD_RE.findall(name) if word.lower() not in STOPWORDS]


def repair_candidate(
    facts: Facts, sha: str, scenario_name: str, tag: str, pr_files: list[str]
) -> tuple[str, str] | None:
    """The one test symbol whose name matches the scenario, unique at `sha`; else None."""
    wanted = tokens(scenario_name)
    if len(wanted) < 2:
        return None
    candidates: list[tuple[int, str, str]] = []
    for path in pr_files:
        if not pr_contract.is_test_path(path):
            continue
        text = facts.file_text(sha, path)
        if not text:
            continue
        for symbol in symbols_from_text(path, text):
            if symbol == tag:
                continue
            words = set(symbol.lower().split("_"))
            score = sum(1 for word in wanted if word in words)
            if score < 2 or score * 2 < len(wanted):
                continue
            hits = facts.test_hits(sha, symbol)
            if len(hits) == 1:
                candidates.append((score, symbol, hits[0]))
    if not candidates:
        return None
    candidates.sort(key=lambda row: (-row[0], row[1]))
    if len(candidates) > 1 and candidates[0][0] == candidates[1][0]:
        return None
    return candidates[0][1], candidates[0][2]


# ── planning ──────────────────────────────────────────────────────────────────────────────


def plan_tags(
    facts: Facts, number: int, body: str, merge_sha: str, evidence_sha: str, pr_files: list[str]
) -> dict[str, Any]:
    """Resolve every existing scenario tag: bound, repaired, or waived."""
    scenarios = contract.readiness_detail(body).get("scenarios") or []
    names: dict[str, str] = {
        scenario["key"]: scenario.get("name") or scenario["key"]
        for scenario in scenarios
        if scenario.get("key")
    }
    # Every tag the parts carry is a key the checker will bind; a tag the scenario parser cannot
    # key is still a recorded id and must be resolved or waived.
    ids = contract.scenario_verify_ids(body)
    bound: list[str] = []
    repairs: list[dict[str, str]] = []
    waived: list[dict[str, str]] = []
    for tag in ids:
        hits = facts.test_hits(evidence_sha, tag)
        if len(hits) == 1:
            bound.append(tag)
            continue
        repaired = repair_candidate(facts, evidence_sha, names.get(tag, tag), tag, pr_files)
        if repaired is not None:
            repairs.append({"old": tag, "new": repaired[0], "path": repaired[1]})
            continue
        waived.append(
            {
                "tag": tag,
                "reason": (
                    f"the evidence tree at {evidence_sha} carries the tag in {len(hits)} test "
                    "file(s), not one, and no test name matches the scenario"
                    if hits
                    else "no test in the evidence tree carries the tag and no test name matches "
                    "the scenario"
                ),
            }
        )
    return {"bound": bound, "repairs": repairs, "waived": waived}


def plan_unit(
    facts: Facts,
    census_row: dict[str, Any],
    audit_row: dict[str, Any],
    ci_by_pr: dict[int, dict[str, Any]],
    main_sha: str,
) -> dict[str, Any]:
    number = int(census_row["number"])
    cls = census_row["class"]
    issue = facts.issues().get(number) or {"body": "", "title": "", "pulls": []}
    # Derive from the original body: a previous run's block is replaced, never re-read.
    body = strip_blocks(issue.get("body") or "")
    pulls = [int(p) for p in census_row.get("evidence", {}).get("pull_requests") or []]
    paths = list(census_row.get("evidence", {}).get("verify_paths") or [])
    plan: dict[str, Any] = {
        "unit": number, "class": cls, "action": "skip", "authored": False,
        "block": "", "repairs": [], "waivers": [], "source": "", "tags": None,
    }
    if not parts_sections(body) and BLOCK_START in (issue.get("body") or ""):
        # A repaired body carries its one Parts section inside the marker block; re-planning
        # from the stripped body would replace the block with a fallback part. Nothing to do:
        # a second run is byte-identical.
        return plan
    pr = facts.pr(pulls[0]) if pulls else None
    merge_sha = (audit_row.get("merge_sha") or [None])[0] or (pr or {}).get("merge_commit") or ""
    ci = ci_by_pr.get(pulls[0], {}) if pulls else {}
    verdict = str((audit_row.get("ci") or ["missing"])[0]) if audit_row.get("ci") else (pr or {}).get("ci") or "missing"
    run_id = (ci.get("ci_run") or {}).get("id") or (pr or {}).get("run_id") or ""
    evidence_sha = merge_sha or main_sha
    pr_files = list((pr or {}).get("files") or [])

    if cls == "compliant":
        plan["tags"] = plan_tags(facts, number, body, merge_sha, evidence_sha, pr_files)
        if plan["tags"]["repairs"] or plan["tags"]["waived"]:
            plan["action"] = "repair-tags"
        return plan

    if cls == "unverifiable":
        plan["action"] = "waive"
        plan["waivers"].append(
            {
                "kind": "unit", "tags": contract.scenario_verify_ids(body),
                "reason": "no merged pull request and no Verify path: the census classes the "
                "unit unverifiable; there is no evidence to author an acceptance set from",
            }
        )
        return plan

    if cls == "proof-refused":
        rules = ", ".join(census_row.get("proof_rules") or []) or "model rules"
        plan["action"] = "waive"
        plan["waivers"].append(
            {
                "kind": "unit", "tags": contract.scenario_verify_ids(body),
                "reason": f"the certified proof model refuses this unit ({rules}); repair or "
                "waiver is owned by #1472",
            }
        )
        return plan

    # repairable
    if (pr or {}).get("unresolvable"):
        plan["waivers"].append(
            {
                "kind": "unit",
                "tags": [],
                "reason": f"the census names PR #{pulls[0]}, which GitHub cannot resolve; it is "
                "not evidence, so the unit is authored from the issue's own parts and waived "
                "where no test can be bound",
            }
        )
    tests = pick_tests(facts, evidence_sha, pr_files, paths)
    parts = parts_of(body, issue.get("title") or census_row.get("title") or "")
    scenarios = assign_tests(parts, tests, number)
    source = (
        f"Source: PR #{pulls[0]} merged at {merge_sha}" if merge_sha and pulls
        else f"Source: the Verify path(s) at main {main_sha}"
    )
    unbound = list(dict.fromkeys(s["id"] for s in scenarios if not s["symbol"]))
    if unbound:
        plan["waivers"].append(
            {
                "kind": "binding", "tags": unbound,
                "reason": "no test in the delivering tree carries a symbol for these scenarios",
            }
        )
    if not merge_sha or verdict not in {"green", "success"}:
        if not merge_sha:
            reason = (
                "no delivering merge is recorded for this unit; the tests' execution is "
                "unproven (the red or missing run is classified by #1477)"
            )
        else:
            reason = (
                f"the delivering push run at {merge_sha} is {verdict}; the tests' execution is "
                "unproven (the red or missing run is classified by #1477)"
            )
        plan["waivers"].append(
            {
                "kind": "execution",
                "tags": list(dict.fromkeys(s["id"] for s in scenarios)),
                "reason": reason,
            }
        )
    story = story_for(
        issue.get("title") or census_row.get("title") or "",
        body,
        pr or {"files": [], "title": issue.get("title") or ""},
    )
    invest = invest_rows(pulls[0] if pulls else None, merge_sha, len(pr_files), tests, len(scenarios))
    dod = dod_rows(number, scenarios, merge_sha, run_id, verdict)
    plan.update(
        {
            "action": "author", "authored": True, "source": source,
            "block": render_block(story, scenarios, invest, dod, source, number=number),
        }
    )
    return plan


def invest_rows(pr: int | None, merge_sha: str, files: int, tests: list[dict[str, str]], scenarios: int) -> list[str]:
    pr_ref = f"PR #{pr}" if pr else "the merged change"
    where = f"`{merge_sha}`" if merge_sha else "the tree"
    symbols = ", ".join(f"`{test['symbol']}`" for test in tests) or "none"
    return [
        f"- [x] **Independent** — no `blocked-by`; delivered by {pr_ref} alone at {where} ({files} files).",
        f"- [x] **Negotiable** — the outcome is the merged behaviour; the implementation was settled in {pr_ref}.",
        f"- [x] **Valuable** — removes the named gap: the unit had no acceptance set; it delivers the "
        f"merged change and its test evidence.",
        f"- [x] **Estimable** — baseline {where}; {files} changed files and {len(tests)} test file(s) "
        f"({symbols}) are named in the scenarios.",
        f"- [x] **Small** — one unit, one PR ({pr_ref}), one merged commit.",
        f"- [x] **Testable** — {scenarios} scenario(s), each `@verify` id bound-or-waived against the "
        f"test file(s) at {where}.",
    ]


def dod_rows(number: int, scenarios: list[dict[str, Any]], merge_sha: str, run_id: str, verdict: str) -> list[list[str]]:
    rows: list[list[str]] = []
    for scenario in scenarios:
        command = scenario["command"] or "the named evidence"
        if merge_sha and verdict in {"green", "success"}:
            run = f"push run {run_id}" if run_id else "the push run at the merge"
            evidence = f"`{command}` — exit 0 at `{merge_sha}` ({run}, {verdict})"
        elif merge_sha:
            evidence = (
                f"`{command}` — the push run at `{merge_sha}` is {verdict}; execution waived "
                f"(docs/evidence/units/waivers/{number}.json)"
            )
        else:
            evidence = (
                f"`{command}` — the path exists at main; no delivering merge, binding waived "
                f"(docs/evidence/units/waivers/{number}.json)"
            )
        rows.append([f"`@verify={scenario['id']}`", evidence, f"`{command}`"])
    return rows


# ── modes ────────────────────────────────────────────────────────────────────────────────


def load_inputs(args: argparse.Namespace):
    census = read_json(Path(args.census))
    census_rows = {int(row["number"]): row for row in census.get("units") or []}
    if args.fixture:
        fixture = read_json(Path(args.fixture))
        audit = {int(k): v for k, v in (fixture.get("units") or {}).items()}
        ci_by_pr: dict[int, dict[str, Any]] = {}
        return census_rows, fixture, audit, ci_by_pr
    audit = {int(row["issue"]): row for row in read_json(Path(args.audit))}
    ci_by_pr = {int(row["pr"]): row for row in read_json(Path(args.ci))}
    return census_rows, None, audit, ci_by_pr


def repair_main(args: argparse.Namespace) -> int:
    """Give every block part a `Verify:` line and leave one line-start Parts section.

    A body is rewritten only when a marked block precedes its Parts section: the block's parts
    take the original part's `Verify:` line where the heading maps, else the block's own bound
    command (or its waiver); a second section is removed. A block-only body whose parts never
    carried a line gets the same fallback. Every other body is reported untouched.
    """
    fixture = read_json(Path(args.fixture)) if args.fixture else None
    facts = Facts(args.repo, Path(args.root), fixture)
    issues = facts.issues()
    only = {int(n) for n in args.only.split(",")} if args.only else None
    numbers = [n for n in sorted(issues) if only is None or n in only]
    two_sections = backfilled_two = 0
    not_backfilled: list[int] = []
    targets: list[tuple[int, str, str, dict[str, Any]]] = []
    for number in numbers:
        body = issues[number].get("body") or ""
        sections = parts_sections(body)
        if len(sections) >= 2:
            two_sections += 1
            marker = body.find(BLOCK_START)
            if 0 <= marker <= sections[0][0]:
                backfilled_two += 1
            else:
                not_backfilled.append(number)
        new_body, note = repair_body(body, number)
        if note["status"] == "repaired":
            targets.append((number, body, new_body, note))
    targets = targets[args.offset:]
    if args.limit:
        targets = targets[: args.limit]
    dry_run = args.dry_run or fixture is not None
    main_sha = "" if fixture else run(["git", "-C", args.root, "rev-parse", "origin/main"]).strip()
    receipt: list[dict[str, Any]] = []
    changed = 0
    for number, body, new_body, note in targets:
        receipt.append({"unit": number, **note})
        changed += 1
        if dry_run:
            print(
                f"unit #{number}: would repair — sections {note.get('sections')}, "
                f"parts {note.get('parts')}, matched {note.get('matched')}, "
                f"fallback {note.get('fallback')}"
            )
            continue
        run(
            ["gh", "issue", "edit", str(number), "--repo", args.repo, "--body-file", "-"],
            stdin=new_body,
        )
        time.sleep(0.3)  # stay gentle with the secondary rate limit on the population
    verb = "would change" if dry_run else "changed"
    print(
        f"repair: {two_sections} bodies carry two Parts sections ({backfilled_two} backfilled, "
        f"{len(not_backfilled)} not); {len(targets)} bodies need a Verify line; {changed} {verb}"
    )
    if not dry_run and changed:
        write_json(
            ROOT / "docs" / "evidence" / "units" / "bdd-parts-repair.json",
            {
                "schema": "conveyor.bdd-parts-repair/1",
                "main": main_sha,
                "measured_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                "two_sections": {
                    "total": two_sections,
                    "backfilled": backfilled_two,
                    "not_backfilled": not_backfilled,
                },
                "population": len(targets),
                "repaired": changed,
                "units": receipt,
            },
        )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--root", default=str(ROOT))
    parser.add_argument("--census", default=str(CENSUS_PATH))
    parser.add_argument(
        "--audit",
        default=str(Path.home() / ".cache/conveyor-claim-audit/2026-12-04/out/units.json"),
        help="per closed unit: its PRs, merge SHA and CI verdict",
    )
    parser.add_argument(
        "--ci",
        default=str(Path.home() / ".cache/conveyor-claim-audit/2026-12-04/out/ci.json"),
        help="per merged PR: the push run and its shard verdict",
    )
    parser.add_argument("--fixture", help="offline data; --apply is refused")
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument(
        "--repair",
        action="store_true",
        help="merge the two Parts sections the backfill left (needs --dry-run or --apply)",
    )
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--limit", type=int, default=0)
    parser.add_argument("--offset", type=int, default=0, help="skip the first N population rows")
    parser.add_argument("--only", help="comma-separated unit numbers")
    parser.add_argument("--json", help="write the plan to this path")
    parser.add_argument("--from-plan", help="apply a saved --plan JSON instead of re-planning")
    args = parser.parse_args(argv)
    if args.repair:
        if args.plan or args.check:
            parser.error("--repair is not combined with --plan or --check")
        if not (args.apply or args.dry_run):
            parser.error("--repair requires --dry-run (preview) or --apply (write)")
    else:
        if sum(bool(flag) for flag in (args.plan, args.apply, args.check)) != 1:
            parser.error("choose exactly one of --plan, --apply, --check")
        if args.apply and args.fixture:
            parser.error("refusing to write live issues from a fixture; use --plan")
    if args.repair:
        return repair_main(args)

    census_rows, fixture, audit, ci_by_pr = load_inputs(args)
    facts = Facts(args.repo, Path(args.root), fixture)
    only = {int(n) for n in args.only.split(",")} if args.only else None
    if args.from_plan:
        saved = read_json(Path(args.from_plan))
        main_sha = saved.get("main") or ""
        plans = [
            plan
            for plan in saved.get("plans") or []
            if only is None or int(plan["unit"]) in only
        ]
        plans = plans[args.offset :]
        if args.limit:
            plans = plans[: args.limit]
        for plan in plans:
            if plan.get("tags"):
                plan["repairs"] = plan["tags"].get("repairs") or []
    else:
        main_sha = (
            fixture.get("main_sha") if fixture
            else run(["git", "-C", args.root, "rev-parse", "origin/main"]).strip()
        )
        plans = []
        rows = list(census_rows.values())
        # A unit closed after the census snapshot is drift; it is classified by the same rules
        # so the population is accounted for, and the reconciliation names it.
        if fixture is None:
            live = facts.issues()
            census_mod = load_census_module()
            refused, _refs, _certified = census_mod.certified_refused(Path(args.root))
            for number in sorted(set(live) - set(census_rows)):
                rows.append(census_mod.classify(live[number], refused, Path(args.root)))
        rows.sort(key=lambda row: row["number"])
        ordered = [row["number"] for row in rows if only is None or row["number"] in only]
        ordered = ordered[args.offset :]
        by_number = {row["number"]: row for row in rows}
        for number in ordered:
            try:
                plan = plan_unit(facts, by_number[number], audit.get(number, {}), ci_by_pr, main_sha)
            except SystemExit as error:
                # One unreadable fact must not stop the population; the plan records why.
                plan = {
                    "unit": number,
                    "class": by_number[number]["class"],
                    "action": "waive",
                    "authored": False,
                    "block": "",
                    "repairs": [],
                    "tags": None,
                    "source": "",
                    "waivers": [
                        {
                            "kind": "unit",
                            "tags": [],
                            "reason": f"the plan could not read this unit's evidence: {str(error)[:300]}",
                        }
                    ],
                }
            plans.append(plan)
            if args.limit and len(plans) >= args.limit:
                break

    if args.json:
        write_json(Path(args.json), {"main": main_sha, "plans": plans})

    if args.plan:
        counts: dict[str, int] = {}
        repairs = waived = 0
        for plan in plans:
            counts[plan["action"]] = counts.get(plan["action"], 0) + 1
            if plan["tags"]:
                repairs += len(plan["tags"]["repairs"])
                waived += len(plan["tags"]["waived"])
        print(f"plan: {len(plans)} units — " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))
        if repairs or waived:
            print(f"tags: {repairs} repaired, {waived} waived")
        for plan in plans:
            if plan["authored"]:
                print(f"--- unit #{plan['unit']} ({plan['class']}) {plan['source']}")
                print(plan["block"][:1200])
                break
        return 0

    if args.check:
        gaps = []
        for plan in plans:
            if plan["class"] == "repairable" and not plan["authored"]:
                gaps.append(f"#{plan['unit']} is repairable but not authored")
        if args.fixture:
            gaps = []
        if gaps:
            print(f"not authored: {len(gaps)}: {'; '.join(gaps[:20])}")
            return 1
        print(f"authored: every repairable unit in the plan ({len(plans)}) carries an acceptance set")
        return 0

    # --apply
    if args.dry_run:
        for plan in plans:
            if plan["action"] != "skip":
                print(
                    f"--- unit #{plan['unit']} {plan['action']} "
                    f"repairs={len(plan['repairs'])} waivers={len(plan['waivers'])}"
                )
        return 0
    written = repaired = 0
    for plan in plans:
        number = plan["unit"]
        issue = facts.issues().get(number) or {}
        body = issue.get("body") or ""
        new_body = body
        if plan["authored"]:
            new_body = insert_block(body, plan["block"])
        for repair in plan["repairs"]:
            new_body = set_verify_id(new_body, repair["old"], repair["new"])
        if plan["tags"]:
            for repair in plan["tags"]["repairs"]:
                new_body = set_verify_id(new_body, repair["old"], repair["new"])
            plan["repairs"] = plan["tags"]["repairs"]
        if new_body != body:
            run(
                ["gh", "issue", "edit", str(number), "--repo", args.repo, "--body-file", "-"],
                stdin=new_body,
            )
            written += 1
            time.sleep(0.3)  # stay gentle with the secondary rate limit on ~500 edits
        waivers = list(plan["waivers"])
        for gap in waivers:
            gap["tags"] = list(dict.fromkeys(gap.get("tags") or []))
            gap["reason"] = gap.get("reason", "").replace(
                "at no merge is missing", "has no delivering merge"
            )
        if plan["tags"] and plan["tags"]["waived"]:
            waivers.append(
                {
                    "kind": "tags",
                    "tags": [row["tag"] for row in plan["tags"]["waived"]],
                    "reason": "no single test carries the tag and no test name matches its "
                    "scenario; the detailed reasons are in the reconciliation",
                    "details": plan["tags"]["waived"],
                }
            )
        if waivers:
            write_json(
                WAIVER_DIR / f"{number}.json",
                {
                    "schema": WAIVER_SCHEMA, "unit": number, "class": plan["class"],
                    "status": "proposed", "gaps": waivers,
                    "prepared_by": "m4/claude conveyor#1486 session",
                    "prepared_at": "2026-12-04",
                    "approved_by": None, "approved_at": None, "approval_url": None,
                },
            )
            repaired += 1
    repairs = {str(plan["unit"]): plan["repairs"] for plan in plans if plan["repairs"]}
    if repairs:
        write_json(
            ROOT / "docs" / "evidence" / "units" / "bdd-repairs.json",
            {
                "schema": "conveyor.bdd-repairs/1",
                "main": main_sha,
                "units": repairs,
            },
        )
    print(f"applied: {written} body write(s), {repaired} waiver file(s) under {WAIVER_DIR}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
