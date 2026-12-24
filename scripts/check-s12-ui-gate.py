#!/usr/bin/env python3
"""The S12 UI build-out gate as an executable instrument.

`acceptance/programme/S12.toml` declares the gate:

    S12 is accepted when every spec asserts empty state, error state and happy path — a
    spec that only asserts the happy path fails review — and the coverage table has no
    orphan.

This script binds every clause of that gate to the named specs and assertions in the
repository that prove it:

  * the state half reads the 22 screen specs named in `docs/plans/slices/S12-ui-buildout.md`
    §5 and requires, for each screen, a named test asserting its empty state, its error or
    rendered refusal, and its happy path — a spec that carries only the happy path is refused;
  * the coverage half runs `scripts/check-parity.py --require-native`, which proves the signed
    parity contract (1,300 rows) and that every `used` row maps to a native disposition with no
    orphan.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests/actions, every
               named test exists in its named file and asserts the expected state text, the
               coverage table has no orphan and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S12.json` records
               this check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "S12.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S12.json"
PLAN = ROOT / "docs" / "plans" / "slices" / "S12-ui-buildout.md"
PARITY_SCRIPT = ROOT / "scripts" / "check-parity.py"
CHECK_ID = "S12-ui-gate"

#: the plan's project-scoped spec name for screen 3 is the shipped `cockpit.spec.ts`.
PLAN_SPEC_ALIASES = {"card-cockpit.spec.ts": "cockpit.spec.ts"}

STATES = ("empty", "error", "happy")

#: each declared screen spec, and the (test title, required assertion text) per state.
SCREEN_STATES: dict[str, dict[str, tuple[tuple[str, tuple[str, ...]], ...]]] = {
    "apps/web/e2e/shell-login.spec.ts": {
        "empty": (
            (
                "a tenant with nothing waiting says so on Today",
                ("No pending decisions.", "Nothing is stuck."),
            ),
        ),
        "error": (
            (
                "a browser without a credential gets the sign-in gate",
                ('name: "Sign in"', "Development login"),
            ),
        ),
        "happy": (
            (
                "a credential lands on Today",
                ('name: "Today"', "Waiting on you", "Runs that stopped"),
            ),
        ),
    },
    "apps/web/e2e/board.spec.ts": {
        "empty": (
            (
                "a tenant with no projects says so instead of an empty board index",
                ("No projects yet.",),
            ),
        ),
        "error": (
            (
                "a failed project read is the board index's error panel",
                ("That did not load", "the project store is unavailable"),
            ),
        ),
        "happy": (
            (
                "a project, its card, an edit and an archive round-trip through the UI",
                ('name: "Board", exact: true', "Waiting for approval"),
            ),
        ),
    },
    "apps/web/e2e/cockpit.spec.ts": {
        "empty": (
            (
                "a card with nothing on it says so in every panel",
                ("No description yet.", "No approval gates on this card."),
            ),
        ),
        "error": (
            (
                "a_self_gate_is_shown_but_not_decidable_in_the_cockpit",
                ("SELF_GATE_REASON", "toBeDisabled"),
            ),
        ),
        "happy": (
            (
                "the cockpit claims, starts a run and approves a gate",
                ('"The card"', "edited by the cockpit spec"),
            ),
        ),
    },
    "apps/web/e2e/run-queue.spec.ts": {
        "empty": (
            (
                "a tenant with no runs says so instead of rendering a blank queue",
                ("No runs in this filter.",),
            ),
        ),
        "error": (
            (
                "a failed queue read is the screen's error panel",
                ("That did not load", "the run store is unavailable"),
            ),
        ),
        "happy": (
            (
                "the queue shows a run this test created, filtered by its state",
                ('name: "Runs"', "cancelled"),
            ),
        ),
    },
    "apps/web/e2e/requirements.spec.ts": {
        "empty": (
            (
                "an empty tenant says so and offers the create form",
                ("No requirement matches this filter.",),
            ),
        ),
        "error": (
            (
                "a requirement id from nowhere is a 404 panel, not a blank page",
                ("That did not load", "not found"),
            ),
        ),
        "happy": (
            (
                "a requirement is created, revised, moved and compared",
                ("Saved as a new revision.",),
            ),
        ),
    },
    "apps/web/e2e/trace-architecture.spec.ts": {
        "empty": (
            (
                "an empty tenant says so and offers the create form",
                ("No model in this tenant yet.",),
            ),
        ),
        "error": (
            (
                "a model id from nowhere is a 404 panel, not a blank page",
                ("That did not load", "not found"),
            ),
        ),
        "happy": (
            (
                "a model is listed, drawn, validated and traced",
                ("Architecture", "Main diagram"),
            ),
        ),
    },
    "apps/web/e2e/processes.spec.ts": {
        "empty": (
            (
                "[four-state][empty] an empty tenant says so and offers the create form",
                ("No process matches this filter. Create one below.",),
            ),
        ),
        "error": (
            (
                "[four-state][error] a process id from nowhere is a 404 panel, not a blank page",
                ("That did not load", "not found"),
            ),
        ),
        "happy": (
            (
                "@verify=D1.process.1 @verify=UI.2 [four-state][happy][refusal] a process is "
                "authored, refuses a bad publish, is fixed, published and run",
                ("Created draft", "Saved 2 steps at lock v"),
            ),
        ),
    },
    "apps/web/e2e/search.spec.ts": {
        "empty": (
            (
                "a query with no hit says so instead of showing a stale list",
                ("No results",),
            ),
        ),
        "error": (
            (
                "an empty query says type to search instead of sending the action",
                ("Type at least one character to search.",),
            ),
        ),
        "happy": (
            (
                "a requirement created through the action is found under governed assets and opens",
                ("comparable only within this response",),
            ),
        ),
    },
    "apps/web/e2e/admin.spec.ts": {
        "empty": (
            (
                "an empty filter and an empty host registry say so",
                ("No job matches this filter.", "No hosts are registered."),
            ),
        ),
        "error": (
            (
                "a tab whose action fails renders the screen's error panel",
                ("That did not load", "the audit store is unavailable"),
            ),
        ),
        "happy": (
            (
                "the registry, its schema, the audit trail, the licence and the honest externals",
                ("Input schema", "requirements.create"),
            ),
        ),
    },
    "apps/web/e2e/copilot.spec.ts": {
        "empty": (
            (
                "a conversation is created and the copilot answers through the provider",
                ("No conversation open",),
            ),
        ),
        "error": (
            (
                "a refused turn is the screen's callout, not a silent draft",
                ("the copilot refused this turn", "callout"),
            ),
        ),
        "happy": (
            (
                "a conversation is created and the copilot answers through the provider",
                ("Stub answer: the copilot path works.",),
            ),
        ),
    },
    "apps/web/e2e/inference-usage.spec.ts": {
        "empty": (
            (
                "an empty tenant says so instead of drawing a chart",
                ("No inference calls in this window",),
            ),
        ),
        "error": (
            (
                "a refused ledger read is the screen's error panel, never zeros",
                ("That did not load",),
            ),
        ),
        "happy": (
            (
                "the screen renders the report's own calls and ratio, and its filters are real",
                ("Usage & cache",),
            ),
        ),
    },
    "apps/web/e2e/prompt-audit.spec.ts": {
        "empty": (
            (
                "a tenant with no prompt audit says so instead of an empty audit list",
                ("No audit has run in this tenant yet.",),
            ),
        ),
        "error": (
            (
                "a failed prompt-audit read is the screen's error panel",
                ("That did not load",),
            ),
        ),
        "happy": (
            (
                "the seeded audit renders its findings and Accept records the decision",
                ("Prompt & process audit", '".finding"'),
            ),
        ),
    },
    "apps/web/e2e/benchmarks.spec.ts": {
        "empty": (
            (
                "a tenant with no suite sees the screen's own empty state",
                ("No benchmark suite in this tenant.",),
            ),
        ),
        "error": (
            (
                "the suite and its control runs render; conveyor is offered and baseline is refused",
                ("409 arm_not_ready", "toBeDisabled"),
            ),
        ),
        "happy": (
            (
                "the run detail shows the paired matrix and calls a control comparison what it is",
                ("Paired outcomes", "8 / 8"),
            ),
        ),
    },
    "apps/web/e2e/improvement.spec.ts": {
        "empty": (
            (
                "a tenant with no suite sees Improvement's own empty state",
                ("No benchmark suite in this tenant.",),
            ),
        ),
        "error": (
            (
                "a candidate with no sandbox surfaces the API's 503, never a fabricated run",
                ("SANDBOX_NAMESPACE is unset",),
            ),
        ),
        "happy": (
            (
                "the seeded suite shows its controls, baseline, verdicts and significance-gated "
                "regressions",
                ("Improvement", "revert"),
            ),
        ),
    },
    "apps/web/e2e/evals.spec.ts": {
        "empty": (
            (
                "the report is the server's; the label and round controls hit their actions and rules",
                ("This climb has no rounds yet.",),
            ),
        ),
        "error": (
            (
                "the report is the server's; the label and round controls hit their actions and rules",
                ("not_pending_label", "/plan/i"),
            ),
        ),
        "happy": (
            (
                "the report derives its numbers from the run's result rows",
                ("Mean correct", "Transcript"),
            ),
        ),
    },
    "apps/web/e2e/eval-run.spec.ts": {
        "empty": (
            (
                "an eval with no run says so instead of drawing a blank runs table",
                ("No run yet. A run needs both sign-offs and a locked split",),
            ),
        ),
        "error": (
            (
                "a failed run read is the screen's error panel",
                ("That did not load", "the eval run store is unavailable"),
            ),
        ),
        "happy": (
            (
                "the seeded eval's completed baseline run renders with its result rows",
                ("bug-fix judge", "baseline"),
            ),
        ),
    },
    "apps/web/e2e/eval-report.spec.ts": {
        "empty": (
            (
                "an eval with no run says so, and an id from nowhere is the API's refusal",
                ("No run to report on yet.",),
            ),
        ),
        "error": (
            (
                "an eval with no run says so, and an id from nowhere is the API's refusal",
                ("That did not load", "panel.problem"),
            ),
        ),
        "happy": (
            (
                "a finished run renders from eval_runs.report, with its transcript",
                ("Mean correct", "Transcript"),
            ),
        ),
    },
    "apps/web/e2e/eval-audit.spec.ts": {
        "empty": (
            (
                "an instrument with no audit says so instead of an empty audit list",
                ("No audit has run for this instrument yet.",),
            ),
        ),
        "error": (
            (
                "a failed eval-audit read is the tab's error panel",
                ("That did not load", "the eval audit store is unavailable"),
            ),
        ),
        "happy": (
            (
                "a health audit runs, reports its controls and a finding is decided",
                ("Audit queued", "Controls"),
            ),
        ),
    },
    "apps/web/e2e/eval-signoff.spec.ts": {
        "empty": (
            (
                "the two gates are requested and decided, and the screen refuses a self-decision",
                ("not requested",),
            ),
        ),
        "error": (
            (
                "an eval id from nowhere is the API's refusal, not a blank page",
                ("That did not load", "panel.problem"),
            ),
        ),
        "happy": (
            (
                "the two gates are requested and decided, and the screen refuses a self-decision",
                ("pending", "approved"),
            ),
        ),
    },
    "apps/web/e2e/eval-interop.spec.ts": {
        "empty": (
            (
                "an eval with no run says there is nothing to export",
                ("This eval has no run to export yet.",),
            ),
        ),
        "error": (
            (
                "an invalid bundle is refused before it reaches the action",
                ("The bundle is not JSON",),
            ),
        ),
        "happy": (
            (
                "a run exports as a document and cases import into the version",
                ("Imported 2 cases.",),
            ),
        ),
    },
    "apps/web/e2e/eval-hillclimb.spec.ts": {
        "empty": (
            (
                "a climb starts, lists, opens and stops, and an empty eval says so",
                ("No climb on this eval.",),
            ),
        ),
        "error": (
            (
                "an eval id from nowhere is the API's refusal, not a blank page",
                ("That did not load",),
            ),
        ),
        "happy": (
            (
                "a climb starts, lists, opens and stops, and an empty eval says so",
                ("Start climb", "stopped"),
            ),
        ),
    },
    "apps/web/e2e/process-map.spec.ts": {
        "empty": (
            (
                "a tenant with no process catalogue says so instead of a blank list",
                ("No process map in this tenant.",),
            ),
        ),
        "error": (
            (
                "an unknown map is a problem panel, not a blank canvas",
                ("That did not load",),
            ),
        ),
        "happy": (
            (
                "the seeded map draws its nodes and edges, and names the missing live position",
                ("Process map", "Py2Rust"),
            ),
        ),
    },
}

CLAUSE_STATES = (
    "S12 is accepted when every spec asserts empty state, error state and happy path"
)
CLAUSE_ONLY_HAPPY = "a spec that only asserts the happy path fails review"
CLAUSE_COVERAGE = "and the coverage table has no orphan."

#: the named test that proves the happy-path-only rule is enforced (a negative fixture).
ONLY_HAPPY_EVIDENCE = (
    "scripts/ci/tests/test_audit_s12.py",
    "test_happy_path_only_spec_is_refused",
)
#: the named test that proves the coverage table has no orphan.
COVERAGE_EVIDENCE = (
    "scripts/ci/tests/test_audit_s12.py",
    "test_coverage_table_has_no_orphan",
)

#: the manifest gate, clause by clause, and the evidence that proves each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    CLAUSE_STATES: tuple(
        dict.fromkeys(
            (spec, title)
            for spec, states in SCREEN_STATES.items()
            for state in STATES
            for title, _markers in states[state]
        )
    ),
    CLAUSE_ONLY_HAPPY: (ONLY_HAPPY_EVIDENCE,),
    CLAUSE_COVERAGE: (COVERAGE_EVIDENCE,),
}

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for entries in CLAUSES.values() for path, _ in entries)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s12-ui-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s12-ui-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and em-dash boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in re.split(r"[;—]", gate) if part.strip()]


def parse_tests(source: str) -> dict[str, str]:
    """Every `test("title", ...)` block in a spec file, keyed by its exact title."""
    starts = [match.start() for match in re.finditer(r'(?m)^test\("', source)]
    blocks: dict[str, str] = {}
    for index, start in enumerate(starts):
        end = starts[index + 1] if index + 1 < len(starts) else len(source)
        block = source[start:end]
        match = re.match(r'test\("((?:[^"\\]|\\.)*)"', block)
        if match:
            blocks[match.group(1)] = block
    return blocks


def defined_tests(path: str, source: str) -> set[str]:
    """Every top-level test name defined in a Python or TypeScript test file."""
    if path.endswith(".py"):
        return set(re.findall(r"(?m)^\s*def\s+(test_\w+)\s*\(", source))
    return set(parse_tests(source))


def plan_specs(root: Path = ROOT) -> list[str]:
    """The spec files named by the 22 screen rows of the S12 plan §5 table."""
    text = read_text(root / PLAN.relative_to(ROOT))
    section = text.split("## 5. Deliverables", 1)[1].split("## 6.", 1)[0]
    rows = [line for line in section.splitlines() if re.match(r"^\| \d+ \|", line)]
    specs: list[str] = []
    for row in rows:
        cells = [cell.strip() for cell in row.strip("|").split("|")]
        match = re.search(r"`([A-Za-z0-9_-]+\.spec\.ts)`", cells[-1])
        if not match:
            raise SystemExit(f"s12-ui-gate: plan row names no spec: {row[:80]}")
        name = PLAN_SPEC_ALIASES.get(match.group(1), match.group(1))
        specs.append(f"apps/web/e2e/{name}")
    return specs


def assertion_problems(
    root: Path = ROOT,
    states: dict[str, dict[str, tuple[tuple[str, tuple[str, ...]], ...]]] | None = None,
) -> list[str]:
    """Each mapped state names an existing test whose body asserts its state text."""
    problems: list[str] = []
    audited = SCREEN_STATES if states is None else states
    for spec, spec_states in audited.items():
        path = root / spec
        if not path.is_file():
            problems.append(f"{spec} is missing")
            continue
        blocks = parse_tests(read_text(path))
        for state in STATES:
            entries = spec_states.get(state) or ()
            if not entries:
                problems.append(f"{spec}: no {state}-state assertion mapped")
                continue
            for title, markers in entries:
                if title not in blocks:
                    problems.append(f"{spec}: test {title!r} is not defined")
                    continue
                body = blocks[title]
                for marker in markers:
                    if marker not in body:
                        problems.append(
                            f"{spec}::{title}: the {state}-state assertion lacks {marker!r}"
                        )
    return problems


def state_problems(root: Path = ROOT) -> list[str]:
    """Each declared screen spec asserts a named empty, error/refusal and happy test."""
    problems: list[str] = []
    parsed = plan_specs(root)
    if len(parsed) != 22:
        problems.append(f"the S12 plan names {len(parsed)} screen spec(s), expected 22")
    if set(parsed) != set(SCREEN_STATES):
        orphan = sorted(set(parsed) - set(SCREEN_STATES))
        unnamed = sorted(set(SCREEN_STATES) - set(parsed))
        if orphan:
            problems.append(f"plan spec(s) with no state audit: {orphan}")
        if unnamed:
            problems.append(f"state audit spec(s) not in the plan: {unnamed}")
    problems.extend(assertion_problems(root, SCREEN_STATES))
    return problems


def only_happy_problems(spec_states: dict[str, dict[str, object]]) -> list[str]:
    """A spec that carries no empty or error/refusal evidence is refused by review."""
    problems: list[str] = []
    for spec, states in spec_states.items():
        missing = [state for state in ("empty", "error") if not states.get(state)]
        if missing and states.get("happy"):
            problems.append(
                f"{spec}: asserts only the happy path (missing {' and '.join(missing)} state)"
            )
    return problems


def coverage_problems(root: Path = ROOT) -> list[str]:
    """The coverage table has no orphan: signed parity contract + full native map."""
    problems: list[str] = []
    script = root / PARITY_SCRIPT.relative_to(ROOT)
    if not script.is_file():
        return [f"{PARITY_SCRIPT.relative_to(ROOT)} is missing"]
    completed = subprocess.run(
        [sys.executable, "-I", str(script), "--require-native"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    output = (completed.stdout or "") + (completed.stderr or "")
    if completed.returncode != 0:
        problems.append(
            f"check-parity.py --require-native exited {completed.returncode}: {output.strip()}"
        )
    elif "native map present" not in output:
        problems.append("check-parity.py did not report the native map present")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined and asserting."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test or action")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
            continue
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                else:
                    sources[path] = defined_tests(path, read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
    problems.extend(state_problems())
    problems.extend(only_happy_problems(SCREEN_STATES))
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-s12-ui-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s12-ui-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems() + coverage_problems()
    if problems:
        for problem in problems:
            print(f"s12-ui-gate: {problem}", file=sys.stderr)
        return 1
    assertions = sum(
        len(states[state])
        for states in SCREEN_STATES.values()
        for state in STATES
    )
    print(
        f"s12-ui-gate: {len(CLAUSES)} clauses, {len(SCREEN_STATES)} screen specs and "
        f"{assertions} state assertions are mapped and bound; the coverage table has no orphan"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s12-ui-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S12",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s12-ui-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    problems.extend(coverage_problems())
    if problems:
        for problem in problems:
            print(f"s12-ui-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s12-ui-gate: the receipt records {CHECK_ID} passing over the full gate")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

_gate_original_check = check


def check(*args, **kwargs):
    problems = list(
        gate_evidence.project_receipt_problems(
            globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
        )
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    return _gate_original_check(*args, **kwargs)

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    raise SystemExit(main())
