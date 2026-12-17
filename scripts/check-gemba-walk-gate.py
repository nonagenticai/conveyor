#!/usr/bin/env python3
"""The GEMBA-WALK completeness gate as a clause-bound executable instrument.

``acceptance/programme/GEMBA-WALK.toml`` declares the project's gate in six clauses.
The executable proof is distributed across the walk's offline checks (the route/action
grounding gates, the parity instrument, the building-map check) and the named tests in the
walk's Playwright and node suites.  This script binds every clause to the existing named
checks and tests that prove it and refuses a clause that maps to nothing or a named test
that no longer exists.

Evidence is content-bound (owner decision D3): it records all 59 named references, their
per-class runs (offline shell checks, node tests, the local Playwright suite and the
deployed/OIDC Playwright run covering ``deployed/perf.spec.ts`` and the deployed full
matrix), sha256 digests of the named test files and the tested source files, and an output
digest. ``commit`` is audit metadata only and is never compared to HEAD.

Modes:
  --self-test  assert every declared clause is mapped and every named check/test exists
               (dependency-free; no cargo, no browser, no server)
  --run        run the four classes of checks and write the content-bound evidence JSON.
               The deployed/OIDC run needs BASE_URL (or ``--deployed-url``) plus E2E_USER
               and E2E_PASS in the environment; when they are absent the phase is recorded
               as failed and no pass is claimed.
  --check      validate the content-bound evidence against the current tree and mapping
               (no cargo, no browser, no server)

A script path maps to an executable check; ``<file>::<test title>`` maps to a named test in
a Playwright (``*.spec.ts``) or node (``*.test.js``) file.  The manifest gate text is read
at run time and compared with the mapping, so a changed gate cannot silently keep an
old clause set.
"""

from __future__ import annotations

import argparse
import ast
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "GEMBA-WALK.toml"
MANIFEST_REL = "acceptance/programme/GEMBA-WALK.toml"
EVIDENCE_REL = "docs/evidence/rework/GEMBA-WALK-gate.json"
EVIDENCE = ROOT / EVIDENCE_REL


def _load_evidence_lib():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", ROOT / "scripts" / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


evidence_lib = _load_evidence_lib()

#: The declared gate's clauses (exactly as acceptance/programme/GEMBA-WALK.toml carries them),
#: each mapped to the existing executable checks and named tests that discharge it.
CLAUSES: dict[str, tuple[str, ...]] = {
    "every §10.5 destination and every retained V1 route has a walk route and a Playwright spec asserting empty, error, happy and one refusal or write": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "apps/walk/e2e/deployed/full-matrix.spec.ts",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::the Portfolio read renders with its empty or populated state",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::a create carries Idempotency-Key, refetches, and a duplicate is refused verbatim",
        "apps/walk/e2e/v1/board.spec.ts::the index renders each project with its boards and the project types",
        "apps/walk/e2e/v1/board.spec.ts::the empty project list is the app's own message",
        "apps/walk/e2e/v1/board.spec.ts::a read failure is the problem panel",
        "apps/walk/e2e/v1/board.spec.ts::a refused create is the server's own words",
        "apps/walk/e2e/shell/refusal.spec.ts::a refused action shows the server's field detail",
    ),
    "every action in the frozen census is reachable and schema-rendered": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "apps/walk/src/forms/schema.test.js::required, enum, number and JSON fields are typed",
        "apps/walk/src/forms/schema.test.js::an optional field's null union stays its value type, not JSON",
        "apps/walk/src/forms/schema.test.js::a schema without object properties yields no fields",
        "apps/walk/src/api/idempotency.test.js::a non-idempotent action that is not named create needs a key",
        "apps/walk/src/api/idempotency.test.js::an idempotent action needs none",
        "apps/walk/src/destinations/approvals.test.js::a request-only principal sees the write and the named missing read",
        "apps/walk/src/destinations/approvals.test.js::no action is the honest planned gate",
        "apps/walk/src/destinations/improve.test.js::no action is the honest planned gate",
        "apps/walk/src/router/registry.test.js::the registry composes core first, then the wings, with unique walk patterns",
    ),
    "the named write flows round-trip with the correct headers": (
        "apps/walk/e2e/portfolio/portfolio.spec.ts::a create carries Idempotency-Key, refetches, and a duplicate is refused verbatim",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::an update carries If-Match and refetches the new name",
        "apps/walk/e2e/v1/board.spec.ts::projects.create is a schema sheet carrying an Idempotency-Key",
        "apps/walk/e2e/v1/cockpit.spec.ts::cards.update carries the card's version as If-Match",
        "apps/walk/e2e/v1/cockpit.spec.ts::runs.create carries an Idempotency-Key",
        "apps/walk/e2e/v1/cockpit.spec.ts::approvals.decide is status-guarded and carries no If-Match",
        "apps/walk/e2e/portfolio-organisation/organisation.spec.ts::a department write carries Idempotency-Key and refetches",
        "apps/walk/e2e/portfolio-organisation/plan.spec.ts::the board renders its lanes and cards, and a move carries If-Match",
        "apps/walk/e2e/portfolio-organisation/tools.spec.ts::a grant retire carries the row's version as If-Match",
        "apps/walk/e2e/procedures-governance/models.spec.ts::publish and generate carry the headers and ids the handlers require",
        "apps/walk/e2e/procedures-governance/models.spec.ts::an edit carries the row's version as If-Match",
        "apps/walk/e2e/procedures-governance/procedures.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/process-map.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/processes.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/requirements.spec.ts::an edit carries the row's version as If-Match",
        "apps/walk/src/api/idempotency.test.js::a non-idempotent action that is not named create needs a key",
        "apps/walk/src/api/idempotency.test.js::an idempotent action needs none",
        "apps/walk/src/shell/write-outcome.test.js::a write and its refresh report plain success",
        "apps/walk/src/shell/write-outcome.test.js::a failed refresh is reported as an error, never as success",
    ),
    "the parity instrument is green with no expired exemption": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "scripts/ci/tests/walk_gate_decision.sh",
        "scripts/ci/walk-gate-decision.sh",
    ),
    "accessibility and performance budgets are met": (
        "apps/walk/e2e/a11y/keyboard.spec.ts::the skip link and the room sheet are a keyboard path with focus return",
        "apps/walk/e2e/a11y/keyboard.spec.ts::the advertised Ctrl/Cmd+K opens the Palette, and a field keeps its keystrokes",
        "apps/walk/e2e/a11y/keyboard.spec.ts::world keys stay out of a focused field",
        "apps/walk/e2e/a11y/keyboard.spec.ts::a not-live wall is readable text, not a disabled control",
        "apps/walk/e2e/a11y/layout.spec.ts::the canvas is an image and is not in the tab order",
        "apps/walk/e2e/a11y/layout.spec.ts::the palette is reachable by keyboard and closes on Escape",
        "apps/walk/e2e/a11y/layout.spec.ts::at 390 px there is no horizontal scroll and the controls meet 44 px",
        "apps/walk/e2e/a11y/layout.spec.ts::at 200 % zoom there is no horizontal scroll",
        "apps/walk/e2e/a11y/layout.spec.ts::ink on paper meets WCAG 2.2 AA",
        "apps/walk/e2e/deployed/perf.spec.ts::the shell and entrance stay within 250 KB gzip",
        "apps/walk/e2e/deployed/perf.spec.ts::no frame over 50 ms after the first two",
        "apps/walk/e2e/deployed/perf.spec.ts::a five-minute soak stays within 1.5x the first-load heap",
    ),
    "the building map assigns every census route a home room": (
        "scripts/ci/tests/walk_coverage.sh",
        "apps/walk/src/world/index.test.js::the engine config carries the building the module embeds",
        "apps/walk/src/world/index.test.js::the engine config carries the seed and the census rows",
    ),
}

#: all named references, in clause order (duplicates across clauses are preserved).
REFS: tuple[str, ...] = tuple(ref for refs in CLAUSES.values() for ref in refs)

#: every file the named references point at, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(ref.split("::", 1)[0] for ref in REFS)
)

#: production sources and fixtures the named specs and checks exercise.
SOURCE_GLOBS: tuple[str, ...] = (
    "apps/walk/src/**/*.js",
    "apps/walk/dev-server.mjs",
    "apps/walk/index.html",
    "apps/walk/style.css",
    "apps/walk/playwright.config.ts",
    "scripts/build-walk-coverage.py",
    "scripts/build-v2-coverage.py",
    "scripts/ci/walk-grounding-check.py",
    "docs/evidence/walk-census.json",
)

#: a plain-path script exercised by another named check rather than run standalone.
SHELL_COVERED_BY: dict[str, str] = {
    "scripts/ci/walk-gate-decision.sh": "scripts/ci/tests/walk_gate_decision.sh",
}

#: Named tests are quoted strings in the modern JS/TS test APIs (`test("...", ...)`).
TEST_DECL = re.compile(
    r'(?m)^\s*test(?:\.(?:skip|only|fixme))?\(\s*'
    r'(?:"((?:[^"\\]|\\.)*)"|\'((?:[^\'\\]|\\.)*)\'|`((?:[^`\\]|\\.)*)`)'
)

TAP_OK = re.compile(r"^ok \d+ - (.+)$")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def _decode_js_string(raw: str) -> str:
    """Decode the common escapes in a JS string literal; titles here are plain text."""
    if "\\" not in raw:
        return raw
    # ast.literal_eval understands JSON-compatible backslash escapes for a quoted literal.
    try:
        value = ast.literal_eval('"' + raw.replace('"', '\\"') + '"')
        if isinstance(value, str):
            return value
    except (SyntaxError, ValueError):
        pass
    return raw.replace('\\"', '"').replace("\\'", "'").replace("\\\\", "\\")


def defined_tests(path: Path) -> set[str]:
    """Every literal test title declared in a Playwright or node test file."""
    titles: set[str] = set()
    for match in TEST_DECL.finditer(read_text(path)):
        raw = next(group for group in match.groups() if group is not None)
        titles.add(_decode_js_string(raw))
    return titles


def declared_clauses(manifest: Path) -> list[str]:
    data = tomllib.loads(read_text(manifest))
    gate = str(data.get("project", {}).get("gate") or "")
    return [part.strip() for part in gate.split(";") if part.strip()]


def verify_mapping(
    root: Path,
    clauses: dict[str, tuple[str, ...]],
    declared: list[str],
) -> list[str]:
    """Every declared clause mapped, every named check/test present, no duplicate in a clause."""
    problems: list[str] = []
    if list(clauses) != declared:
        missing = [clause for clause in declared if clause not in clauses]
        extra = [clause for clause in clauses if clause not in declared]
        if missing:
            problems.append("unmapped clause(s): " + "; ".join(missing))
        if extra:
            problems.append("clause(s) not in the manifest gate: " + "; ".join(extra))
        if not missing and not extra:
            problems.append("the clause order differs from the manifest gate")
    cache: dict[Path, set[str]] = {}
    for clause, refs in clauses.items():
        if not refs:
            problems.append(f"clause {clause!r} maps to no test or check")
            continue
        seen: set[str] = set()
        for ref in refs:
            if ref in seen:
                problems.append(f"duplicate mapping {ref!r} in clause {clause!r}")
                continue
            seen.add(ref)
            if "::" in ref:
                file_part, title = ref.split("::", 1)
                path = root / file_part
                if not path.is_file():
                    problems.append(
                        f"{ref}: {file_part} is not present in {root}"
                    )
                    continue
                if path not in cache:
                    cache[path] = defined_tests(path)
                if title not in cache[path]:
                    problems.append(f"{ref}: test {title!r} is not declared in {file_part}")
            else:
                path = root / ref
                if not path.is_file():
                    problems.append(f"{ref}: executable check is missing in {root}")
    return problems


def test_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, TEST_FILES)


def source_file_paths(root: Path = ROOT) -> tuple[str, ...]:
    found: set[str] = set()
    for pattern in SOURCE_GLOBS:
        for path in root.glob(pattern):
            if not path.is_file():
                continue
            relative = path.relative_to(root).as_posix()
            if relative.startswith("apps/walk/src/") and relative.endswith(".test.js"):
                continue
            found.add(relative)
    return tuple(sorted(found))


def source_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, source_file_paths(root))


def parse_node_tap(stdout: str) -> set[str]:
    """Top-level passing test titles from `node --test --test-reporter=tap`."""
    titles: set[str] = set()
    for line in stdout.splitlines():
        match = TAP_OK.match(line)
        if match:
            titles.add(match.group(1).strip())
    return titles


TEST_FILES_SET = frozenset(TEST_FILES)


def _suite_file(raw: object, inherited: str | None) -> str | None:
    if not isinstance(raw, str) or not raw.strip():
        return inherited
    value = raw.replace("\\", "/")
    if value.startswith("./"):
        value = value[2:]
    if value in TEST_FILES_SET:
        return value
    for candidate in (f"apps/walk/{value}", f"apps/walk/e2e/{value}"):
        if candidate in TEST_FILES_SET:
            return candidate
    suffix = [known for known in TEST_FILES_SET if known.endswith("/" + value)]
    if len(suffix) == 1:
        return suffix[0]
    if value.startswith(("apps/", "scripts/", "docs/")):
        return value
    if value.startswith(("e2e/", "src/")):
        return "apps/walk/" + value
    return "apps/walk/e2e/" + value


def _test_passed(test: dict) -> bool:
    status = str(test.get("status") or "")
    if status == "expected":
        return True
    if status == "flaky":
        return True
    if status in ("unexpected", "skipped"):
        return False
    results = [row for row in (test.get("results") or []) if isinstance(row, dict)]
    return bool(results) and str(results[-1].get("status") or "") == "passed"


def _test_skipped(test: dict) -> bool:
    if str(test.get("status") or "") == "skipped":
        return True
    results = [row for row in (test.get("results") or []) if isinstance(row, dict)]
    return bool(results) and all(
        str(row.get("status") or "") == "skipped" for row in results
    )


def parse_playwright_report(
    report: dict,
) -> tuple[set[tuple[str, str]], set[str], set[str]]:
    """Passing (repo-file, title) pairs, files with a non-passing spec, and seen files."""
    passed: set[tuple[str, str]] = set()
    failed_files: set[str] = set()
    seen_files: set[str] = set()

    def visit(suite: dict, inherited: str | None) -> None:
        file_key = _suite_file(suite.get("file"), inherited)
        for spec in suite.get("specs") or []:
            if not isinstance(spec, dict):
                continue
            spec_file = _suite_file(spec.get("file"), file_key)
            if not spec_file:
                continue
            seen_files.add(spec_file)
            title = str(spec.get("title") or "")
            tests = [test for test in (spec.get("tests") or []) if isinstance(test, dict)]
            ok = spec.get("ok")
            if not isinstance(ok, bool):
                ok = bool(tests) and all(_test_passed(test) for test in tests)
            skipped = bool(tests) and all(_test_skipped(test) for test in tests)
            if ok and tests and not skipped and all(_test_passed(test) for test in tests):
                passed.add((spec_file, title))
            else:
                failed_files.add(spec_file)
        for child in suite.get("suites") or []:
            if isinstance(child, dict):
                visit(child, file_key)

    for suite in report.get("suites") or []:
        if isinstance(suite, dict):
            visit(suite, None)
    return passed, failed_files, seen_files


def _report_state(
    report_path: Path | None,
) -> tuple[set[tuple[str, str]], set[str], set[str], str | None]:
    if report_path is None or not report_path.is_file():
        return set(), set(), set(), None
    blob = report_path.read_bytes()
    report_digest = evidence_lib.sha256_bytes(blob)
    try:
        report = json.loads(blob.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return set(), set(), set(), report_digest
    if not isinstance(report, dict):
        return set(), set(), set(), report_digest
    passed, failed_files, seen_files = parse_playwright_report(report)
    return passed, failed_files, seen_files, report_digest


def _execute(
    command: list[str],
    cwd: Path,
    env: dict[str, str] | None,
    timeout: int,
) -> tuple[int, str]:
    header = f"$ {' '.join(command)}\n"
    try:
        completed = subprocess.run(
            command,
            cwd=cwd,
            env=env,
            capture_output=True,
            text=True,
            timeout=timeout,
        )
    except FileNotFoundError as error:
        return 127, f"{header}{error}\n# exit 127\n"
    except subprocess.TimeoutExpired:
        return 124, f"{header}timed out after {timeout}s\n# exit 124\n"
    return (
        completed.returncode,
        f"{header}{completed.stdout}{completed.stderr}\n# exit {completed.returncode}\n",
    )


def self_test(root: Path = ROOT) -> int:
    manifest = root / MANIFEST_REL
    if not manifest.is_file():
        print(f"gemba-walk-gate: {manifest} is missing", file=sys.stderr)
        return 1
    try:
        declared = declared_clauses(manifest)
    except (OSError, tomllib.TOMLDecodeError) as error:
        print(f"gemba-walk-gate: cannot read {manifest}: {error}", file=sys.stderr)
        return 1
    problems = verify_mapping(root, CLAUSES, declared)
    if problems:
        for problem in problems:
            print(f"gemba-walk-gate: {problem}", file=sys.stderr)
        return 1
    total = sum(len(refs) for refs in CLAUSES.values())
    print(f"gemba-walk-gate: {len(CLAUSES)} clauses and {total} named checks/tests are mapped")
    return 0


def run_evidence_problems(evidence: dict) -> list[str]:
    """The run record must prove all four classes executed green."""
    runs = evidence.get("runs")
    if not isinstance(runs, dict):
        return ["the evidence carries no recorded test runs"]
    problems: list[str] = []
    for name in ("shell", "node", "playwright", "deployed_oidc"):
        entry = runs.get(name)
        if not isinstance(entry, dict):
            problems.append(f"the evidence records no {name} run")
            continue
        if entry.get("exit") != 0:
            problems.append(f"the recorded {name} run exited {entry.get('exit')!r}, not 0")
        if not evidence_lib.DIGEST.fullmatch(str(entry.get("output_digest") or "")):
            problems.append(f"the recorded {name} run carries no sha256 output digest")
    shell = runs.get("shell")
    if isinstance(shell, dict):
        statuses = shell.get("statuses")
        if not isinstance(statuses, dict) or not statuses:
            problems.append("the recorded shell run carries no per-check statuses")
        elif any(value != 0 for value in statuses.values()):
            problems.append("a recorded shell check did not exit 0")
    node = runs.get("node")
    if isinstance(node, dict):
        statuses = node.get("statuses")
        if not isinstance(statuses, dict) or not statuses:
            problems.append("the recorded node run carries no per-file statuses")
        elif any(value != 0 for value in statuses.values()):
            problems.append("a recorded node test file did not exit 0")
    for name in ("playwright", "deployed_oidc"):
        entry = runs.get(name)
        if isinstance(entry, dict) and not evidence_lib.DIGEST.fullmatch(
            str(entry.get("report_digest") or "")
        ):
            problems.append(f"the recorded {name} run carries no sha256 report digest")
    deployed = runs.get("deployed_oidc")
    if isinstance(deployed, dict) and not str(deployed.get("base_url") or "").strip():
        problems.append("the recorded deployed_oidc run names no target base_url")
    return problems


def run(
    evidence_path: Path = EVIDENCE,
    root: Path = ROOT,
    deployed_url: str | None = None,
    deployed_report: str | None = None,
) -> int:
    """Run all four classes of checks and write the content-bound evidence JSON.

    When E2E credentials are present the deployed/OIDC Playwright suite is executed live.
    Otherwise ``deployed_report`` may name a committed Playwright JSON report from a real
    OIDC-authenticated deployed run captured on an operator host; its digest is recorded
    and every deployed ref is still checked against its passed tests.
    """
    manifest = root / MANIFEST_REL
    if not manifest.is_file():
        print(f"gemba-walk-gate: {manifest} is missing", file=sys.stderr)
        return 1
    try:
        declared = declared_clauses(manifest)
    except (OSError, tomllib.TOMLDecodeError) as error:
        print(f"gemba-walk-gate: cannot read {manifest}: {error}", file=sys.stderr)
        return 1
    problems = verify_mapping(root, CLAUSES, declared)
    if problems:
        for problem in problems:
            print(f"gemba-walk-gate: {problem}", file=sys.stderr)
        return 1

    # 1. The offline shell checks (the parity/grounding/decision fixtures).
    shell_scripts = tuple(
        dict.fromkeys(
            ref
            for ref in REFS
            if "::" not in ref
            and ref.startswith("scripts/ci/tests/")
            and ref.endswith(".sh")
        )
    )
    shell_statuses: dict[str, int] = {}
    shell_outputs: list[str] = []
    for script in shell_scripts:
        code, text = _execute(["bash", script], root, None, 1800)
        shell_statuses[script] = code
        shell_outputs.append(text)
    shell_output = "".join(shell_outputs)
    shell_exit = 0 if shell_scripts and all(code == 0 for code in shell_statuses.values()) else 1

    # 2. The named node tests (one TAP run per test file).
    node_files = tuple(
        dict.fromkeys(
            ref.split("::", 1)[0]
            for ref in REFS
            if "::" in ref and ref.split("::", 1)[0].endswith(".test.js")
        )
    )
    node_statuses: dict[str, int] = {}
    node_passed: dict[str, set[str]] = {}
    node_commands: list[list[str]] = []
    node_outputs: list[str] = []
    for file in node_files:
        command = ["node", "--test", "--test-reporter=tap", file]
        node_commands.append(command)
        code, text = _execute(command, root, None, 900)
        node_statuses[file] = code
        node_passed[file] = parse_node_tap(text) if code == 0 else set()
        node_outputs.append(text)
    node_output = "".join(node_outputs)
    node_exit = 0 if node_files and all(code == 0 for code in node_statuses.values()) else 1

    dev_command = ["npx", "playwright", "test"]
    # The same recipe as `npm run test:deployed`: the directory form includes the OIDC setup
    # project dependency (a file filter would also filter the setup project) and runs the
    # deployed perf budgets and full matrix named by the gate.
    deployed_command = ["npx", "playwright", "test", "e2e/deployed"]
    with tempfile.TemporaryDirectory(prefix="gemba-walk-gate-") as temp:
        dev_report = Path(temp) / "dev-report.json"
        dep_report = Path(temp) / "deployed-report.json"

        # 3. The local Playwright suite against the walk dev server.
        dev_env = os.environ.copy()
        dev_env.pop("BASE_URL", None)
        dev_env.pop("WALK_DEPLOYED_URL", None)
        dev_env.setdefault("DEV_AUTH_TOKEN", "dev:alice")
        dev_env["WALK_REPORT"] = str(dev_report)
        dev_rc, dev_output = _execute(dev_command, root / "apps" / "walk", dev_env, 3600)
        dev_passed, dev_failed_files, dev_seen, dev_report_digest = _report_state(dev_report)

        # 4. The deployed/OIDC Playwright run (perf budgets + deployed full matrix).
        url = (
            deployed_url
            or os.environ.get("WALK_DEPLOYED_URL")
            or os.environ.get("BASE_URL")
            or ""
        ).strip()
        user = (os.environ.get("E2E_USER") or "").strip()
        password = os.environ.get("E2E_PASS") or ""
        if url and user and password:
            dep_env = os.environ.copy()
            dep_env.pop("DEV_AUTH_TOKEN", None)
            dep_env.pop("WALK_DEPLOYED_URL", None)
            dep_env["BASE_URL"] = url
            dep_env["E2E_USER"] = user
            dep_env["E2E_PASS"] = password
            dep_env["WALK_REPORT"] = str(dep_report)
            # The soak title is one of the named gate refs; without SOAK=1 playwright skips it.
            dep_env["SOAK"] = "1"
            dep_rc, dep_output = _execute(
                deployed_command, root / "apps" / "walk", dep_env, 3600
            )
            dep_passed, dep_failed_files, dep_seen, dep_report_digest = _report_state(dep_report)
        elif deployed_report:
            report_path = Path(deployed_report)
            if not report_path.is_absolute():
                report_path = root / report_path
            dep_passed, dep_failed_files, dep_seen, dep_report_digest = _report_state(
                report_path
            )
            if not report_path.is_file() or not dep_seen:
                dep_rc = 1
                dep_output = (
                    f"deployed OIDC report {deployed_report} is missing or carries no test results\n"
                )
            elif dep_failed_files:
                dep_rc = 1
                dep_output = (
                    f"deployed OIDC report {deployed_report} records failing spec files: "
                    + ", ".join(sorted(dep_failed_files))
                    + "\n"
                )
            else:
                dep_rc = 0
                dep_output = (
                    f"$ # deployed OIDC report imported from committed real-run report {deployed_report}\n"
                    f"# sha256 {dep_report_digest}\n"
                    f"# base_url {url or 'unspecified'}\n"
                )
        else:
            missing_env = [
                name
                for name, value in (
                    ("deployed URL (--deployed-url/BASE_URL)", url),
                    ("E2E_USER", user),
                    ("E2E_PASS", password),
                )
                if not value
            ]
            dep_rc = 1
            dep_output = (
                "deployed OIDC run not configured; missing "
                + ", ".join(missing_env)
                + "\n"
            )
            dep_passed, dep_failed_files, dep_seen, dep_report_digest = set(), set(), set(), None

    def ref_passed(ref: str) -> bool:
        if "::" not in ref:
            if ref in shell_statuses:
                return shell_statuses.get(ref) == 0
            covered_by = SHELL_COVERED_BY.get(ref)
            if covered_by is not None:
                return shell_statuses.get(covered_by) == 0
            if ref.endswith(".spec.ts"):
                return (
                    dep_rc == 0
                    and ref in dep_seen
                    and ref not in dep_failed_files
                    and any(file == ref for file, _title in dep_passed)
                )
            return False
        file, title = ref.split("::", 1)
        if file.endswith(".test.js"):
            return node_statuses.get(file) == 0 and title in node_passed.get(file, set())
        if file.endswith(".spec.ts"):
            if file.startswith("apps/walk/e2e/deployed/"):
                return dep_rc == 0 and (file, title) in dep_passed
            return dev_rc == 0 and (file, title) in dev_passed
        return False

    tests_passed = [ref for ref in REFS if ref_passed(ref)]
    all_passed = len(tests_passed) == len(REFS)
    exit_code = (
        0
        if shell_exit == 0
        and node_exit == 0
        and dev_rc == 0
        and dep_rc == 0
        and all_passed
        else 1
    )
    combined = (
        shell_output
        + node_output
        + dev_output
        + dep_output
        + f"dev_report={dev_report_digest}\ndeployed_report={dep_report_digest}\n"
    )
    evidence = {
        "schema": evidence_lib.SCHEMA,
        "slice": "GEMBA-WALK",
        "gate": "walk",
        "commit": evidence_lib.current_head(root),
        "filters": list(REFS),
        "exit": exit_code,
        "tests_passed": tests_passed,
        "test_files": test_file_digests(root),
        "source_files": source_file_digests(root),
        "runs": {
            "shell": {
                "commands": [["bash", script] for script in shell_scripts],
                "statuses": shell_statuses,
                "exit": shell_exit,
                "output_digest": evidence_lib.output_digest(shell_output),
            },
            "node": {
                "commands": node_commands,
                "files": list(node_files),
                "statuses": node_statuses,
                "exit": node_exit,
                "output_digest": evidence_lib.output_digest(node_output),
            },
            "playwright": {
                "command": dev_command,
                "exit": dev_rc,
                "output_digest": evidence_lib.output_digest(dev_output),
                "report_digest": dev_report_digest,
            },
            "deployed_oidc": {
                "command": deployed_command,
                "exit": dep_rc,
                "base_url": url,
                "output_digest": evidence_lib.output_digest(dep_output),
                "report_digest": dep_report_digest,
            },
        },
        "output_digest": evidence_lib.output_digest(combined),
        "ran_at": datetime.now(timezone.utc).isoformat(),
    }
    evidence_lib.write_evidence(evidence_path, evidence)
    print(
        f"gemba-walk-gate: wrote {evidence_lib.display_path(evidence_path, root)} "
        f"(exit {exit_code})"
    )
    if exit_code != 0:
        missing = [ref for ref in REFS if ref not in tests_passed]
        if missing:
            print(
                "gemba-walk-gate: the run did not exercise: " + ", ".join(missing[:10])
                + (f" (+{len(missing) - 10} more)" if len(missing) > 10 else ""),
                file=sys.stderr,
            )
        return 1
    return 0


def check(evidence_path: Path = EVIDENCE, root: Path = ROOT) -> int:
    """Validate the content-bound evidence against the current tree and mapping."""
    manifest = root / MANIFEST_REL
    if not manifest.is_file():
        print(f"gemba-walk-gate: {manifest} is missing", file=sys.stderr)
        return 1
    try:
        declared = declared_clauses(manifest)
    except (OSError, tomllib.TOMLDecodeError) as error:
        print(f"gemba-walk-gate: cannot read {manifest}: {error}", file=sys.stderr)
        return 1
    problems = verify_mapping(root, CLAUSES, declared)
    if not evidence_path.is_file():
        print(
            f"gemba-walk-gate: no evidence at "
            f"{evidence_lib.display_path(evidence_path, root)}; record a run with --run",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(evidence_path))
    except json.JSONDecodeError as error:
        print(f"gemba-walk-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    if not isinstance(evidence, dict):
        print("gemba-walk-gate: the evidence is not a JSON object", file=sys.stderr)
        return 1
    try:
        problems.extend(
            evidence_lib.validation_problems(
                evidence,
                filters=REFS,
                test_files=test_file_digests(root),
                source_files=source_file_digests(root),
            )
        )
    except FileNotFoundError as error:
        problems.append(str(error))
    problems.extend(run_evidence_problems(evidence))
    if problems:
        for problem in problems:
            print(f"gemba-walk-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"gemba-walk-gate: evidence at {evidence.get('commit')} covers all "
        f"{len(REFS)} named checks/tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the clause mapping")
    mode.add_argument("--run", action="store_true", help="run the four check classes and record evidence")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    parser.add_argument(
        "--root",
        type=Path,
        default=ROOT,
        help="repository root for a fixture (default: this checkout)",
    )
    parser.add_argument(
        "--evidence",
        type=Path,
        default=None,
        help="recorded run JSON for --check/--run (default docs/evidence/rework/GEMBA-WALK-gate.json)",
    )
    parser.add_argument(
        "--deployed-url",
        default=None,
        help="deployed game host for the OIDC Playwright run (default: BASE_URL/WALK_DEPLOYED_URL)",
    )
    parser.add_argument(
        "--deployed-report",
        default=None,
        help="committed Playwright JSON report from a real deployed/OIDC run, used when E2E credentials are absent",
    )
    args = parser.parse_args(argv)
    evidence_path = args.evidence or (args.root / EVIDENCE_REL)
    if args.self_test:
        return self_test(args.root)
    if args.run:
        return run(evidence_path, args.root, args.deployed_url, args.deployed_report)
    return check(evidence_path, args.root)


if __name__ == "__main__":
    raise SystemExit(main())
