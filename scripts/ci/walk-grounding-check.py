#!/usr/bin/env python3
"""Ground every walk route, and every served action, in a committed Gherkin scenario.

The route contract (conveyor#1488 P1.1):

* one `Scenario:` per route pattern in the coverage record, tagged `@route=<pattern>`;
* exactly one navigation step, `I open "{{WALK_ORIGIN}}<path>"` or `I visit` the same, whose
  path has the pattern's shape (static segments equal, a `:param` segment matches one non-empty
  segment);
* at least one positive and one negative observable assertion from the restricted executor's
  vocabulary (`apps/media/src/browser/gherkin.rs`): `I expect to see`, `the page contains`,
  `I expect the title to be`, `the title is`, `I expect the page to have a ... element`, and the
  negative `I expect not to see` / `I expect no ...`;
* every record route is covered exactly once, and no scenario names a route the record does not
  carry (an orphan), a duplicate, or a malformed feature.

`{{WALK_ORIGIN}}` is not a browser URL: the execution unit substitutes the run's target origin
before the feature is posted to `media.run_gherkin`. Keeping it in the corpus is what stops a
committed feature from pinning the deployed, Keycloak-gated host.

The executor refuses `Background:`, `Scenario Outline:`, `Examples:` and `Rule:`; this checker
refuses them too, so a scenario that grounds a route can always be executed.

The action contract (conveyor#1922 P1.2): every action the served registry exposes — the
`POST /api/actions/<name>/invocations` operations of `served-spec.lock.json`, reconciled against
the frozen census — is grounded in a committed scenario step, or carries an approved exclusion:
a signer, a reason and an expiry that has not passed. A grant names the scenario
(`<feature path>::<scenario name>`) and the exact step text that reaches the action; the action
map records every served action name. An action with neither a step nor an approved exclusion is
app-only: the checker names it and exits 1.

The executed-evidence contract (conveyor#1923 P2.2): every scenario in the committed corpus is
recorded in `walk-evidence.json` with its run id and result. A failed scenario carries the
report that shows it, and the trace artefact when the job published and the record retrieved one
(the job may not upload the trace its report names); a scenario that could not be
dispatched carries the exact reason and, under `--require-run`, counts as a scenario without a
run. The record is written by `scripts/ci/run-walk-gherkin.py`, which executes the corpus
through `media.run_gherkin`; this checker never runs a browser.

Usage:
    python3 -I scripts/ci/walk-grounding-check.py --routes \
        --record walk-live:docs/evidence/walk-coverage.json
    python3 -I scripts/ci/walk-grounding-check.py --routes \
        --record docs/evidence/walk-census.json --features apps/walk/features
    python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json
    python3 -I scripts/ci/walk-grounding-check.py --evidence /tmp/walk-evidence --require-run

`--actions` defaults `--census docs/evidence/walk-census.json`, `--map
docs/evidence/walk-action-map.json` and `--exemptions docs/evidence/walk-exemptions.json`.
`--record` takes a path or `<ref>:<path>`; a ref is resolved with `git show`, trying the name, its
`refs/heads/` form and its `origin/` form. A missing ref exits 2 with the fetch command to run.

Exit status: 0 every route/action is grounded; 1 one or more findings; 2 the record, the served
spec, the action map or the corpus cannot be read (the instrument cannot see its subject).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

ORIGIN = "{{WALK_ORIGIN}}"
FETCH_HINT = "git fetch origin refs/heads/walk-live:refs/heads/walk-live"
DEFAULT_CENSUS = "docs/evidence/walk-census.json"
DEFAULT_ACTION_MAP = "docs/evidence/walk-action-map.json"
DEFAULT_EXEMPTIONS = "docs/evidence/walk-exemptions.json"
INVOCATION_RE = re.compile(r"^POST /api/actions/(.+)/invocations$")

STEP_RE = re.compile(r"^(Given|When|Then|And|\*)\s+(.*)$")
REFUSED_PREFIXES = (
    "Background:",
    "Scenario Outline:",
    "Scenario Template:",
    "Examples:",
    "Rule:",
)
POSITIVE_PREFIXES = (
    "i expect to see ",
    "the page contains ",
    "i expect the title to be ",
    "the title is ",
    "i expect the page to have a ",
)
NEGATIVE_PREFIXES = (
    "i expect not to see ",
    "i expect no ",
)
NAVIGATION_PREFIXES = ("i open ", "i visit ")


class Failure(Exception):
    """A record or corpus that cannot be read at all (exit 2)."""


class Malformed(Exception):
    """A feature line the executor would refuse (exit 1, with file:line)."""

    def __init__(self, path: Path, line: int, message: str) -> None:
        self.path = path
        self.line = line
        self.message = message
        super().__init__(f"{path}:{line}: {message}")


# A deployment can lag the repository: a scenario for a route the live record does not yet
# carry is a note there, not a defect. The repository record stays strict.
ALLOW_ORPHANS = False

def run_git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=False)


def resolve_record(spec: str) -> dict:
    """Read the coverage record from a path or a `<ref>:<path>` git spec."""
    if ":" in spec and not Path(spec).exists():
        ref, path = spec.split(":", 1)
        candidates = [ref]
        if ref in ("walk-live", "refs/heads/walk-live"):
            candidates += [
                "refs/heads/walk-live",
                "origin/walk-live",
                "refs/remotes/origin/walk-live",
            ]
        for candidate in candidates:
            present = run_git("rev-parse", "--verify", "--quiet", f"{candidate}^{{commit}}")
            if present.returncode != 0:
                continue
            shown = run_git("show", f"{candidate}:{path}")
            if shown.returncode != 0:
                raise Failure(
                    f"cannot read {candidate}:{path}: {shown.stderr.strip() or 'git show failed'}"
                )
            try:
                return json.loads(shown.stdout)
            except json.JSONDecodeError as error:
                raise Failure(f"{candidate}:{path} is not JSON: {error}") from error
        raise Failure(f"the ref {ref!r} is not present; fetch it: {FETCH_HINT}")
    try:
        return json.loads(Path(spec).read_text(encoding="utf-8"))
    except OSError as error:
        raise Failure(f"cannot read the record {spec}: {error}") from error
    except json.JSONDecodeError as error:
        raise Failure(f"the record {spec} is not JSON: {error}") from error


def record_patterns(record: dict) -> list[str]:
    """The population the checker is judged against, or a fail-closed error."""
    routes = record.get("routes")
    if not isinstance(routes, list) or not routes:
        raise Failure("the record has no routes; the instrument cannot see its subject")
    patterns: list[str] = []
    for row in routes:
        pattern = row.get("pattern") if isinstance(row, dict) else None
        if not isinstance(pattern, str) or not pattern:
            raise Failure(f"the record carries a route without a pattern: {row!r}")
        patterns.append(pattern)
    duplicates = sorted({p for p in patterns if patterns.count(p) > 1})
    if duplicates:
        raise Failure(f"the record repeats a route pattern: {', '.join(duplicates)}")
    return patterns


def step(line: str) -> tuple[str, str] | None:
    match = STEP_RE.match(line)
    if not match:
        return None
    return match.group(1), match.group(2).strip()


def unquote(value: str) -> str:
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


def shape_matches(pattern: str, path: str) -> bool:
    """The path has the pattern's shape; a `:param` segment matches one non-empty segment."""
    want = [part for part in pattern.split("/") if part]
    have = [part for part in path.split("/") if part]
    if len(want) != len(have):
        return False
    for expected, actual in zip(want, have):
        if expected.startswith(":"):
            if actual == "":
                return False
        elif expected != actual:
            return False
    return True


def parse_feature(path: Path) -> list[dict]:
    """Parse one feature file into scenarios, refusing what the executor refuses."""
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise Failure(f"cannot read {path}: {error}") from error

    feature: str | None = None
    scenarios: list[dict] = []
    pending: list[tuple[str, int]] = []
    current: dict | None = None

    def close() -> None:
        nonlocal current
        if current is not None:
            scenarios.append(current)
            current = None

    for number, raw in enumerate(lines, 1):
        line = raw.strip()
        if not line:
            pending = []
            continue
        if line.startswith("#"):
            continue
        if line.startswith("@"):
            # A tag line follows the previous scenario's steps and opens the tag block for the
            # next one; Gherkin tags never sit between a scenario's steps.
            close()
            pending.extend((token, number) for token in line.split() if token.startswith("@"))
            continue
        if line.startswith("Feature:"):
            if feature is not None:
                raise Malformed(path, number, "a second Feature: line")
            feature = line[len("Feature:") :].strip()
            if not feature:
                raise Malformed(path, number, "a Feature: line needs a name")
            pending = []
            continue
        if line.startswith("Scenario:"):
            if feature is None:
                raise Malformed(path, number, "a Scenario: before the Feature:")
            close()
            current = {
                "name": line[len("Scenario:") :].strip(),
                "line": number,
                "tags": pending,
                "steps": [],
            }
            pending = []
            continue
        refused = next((prefix for prefix in REFUSED_PREFIXES if line.startswith(prefix)), None)
        if refused is not None:
            raise Malformed(
                path,
                number,
                f"{refused[:-1]} is refused by the executor; write a flat Scenario:",
            )
        matched = step(line)
        if matched is None:
            raise Malformed(path, number, f"unsupported Gherkin line: {line!r}")
        if current is None:
            raise Malformed(path, number, "a step outside a Scenario:")
        current["steps"].append((matched[0], matched[1], number))

    close()
    if pending:
        raise Malformed(path, pending[-1][1], "a tag without a Scenario:")
    if feature is None:
        raise Malformed(path, 1, "no Feature: line")
    if not scenarios:
        raise Malformed(path, 1, "the Feature: has no Scenario:")
    return scenarios


def check_scenario(path: Path, scenario: dict, patterns: list[str], findings: list[str]) -> str | None:
    """Check one scenario; return its route key when it is well-formed enough to cross-check."""
    where = f"{path}:{scenario['line']}"
    routes = [(token, line) for token, line in scenario["tags"] if token.startswith("@route=")]
    if not routes:
        findings.append(f"{where}: scenario {scenario['name']!r} carries no @route=<pattern> tag")
        return None
    if len(routes) > 1:
        findings.append(f"{where}: scenario {scenario['name']!r} carries {len(routes)} @route tags")
        return None
    route = routes[0][0][len("@route=") :]
    if not route:
        findings.append(f"{where}: the @route= tag is empty")
        return None
    if not scenario["steps"]:
        findings.append(f"{where}: scenario {route!r} has no steps")
        return None

    navigation = [
        (text, line)
        for _keyword, text, line in scenario["steps"]
        if text.lower().startswith(NAVIGATION_PREFIXES)
    ]
    if len(navigation) != 1:
        findings.append(
            f"{where}: scenario {route!r} must carry exactly one I open/I visit step, found {len(navigation)}"
        )
        return route
    target = unquote(navigation[0][0].split(" ", 2)[2])
    if not target.startswith(ORIGIN):
        findings.append(
            f"{where}: scenario {route!r} opens {target!r}; the navigation URL must start with {ORIGIN}"
        )
        return route
    path_part = target[len(ORIGIN) :]
    if not path_part.startswith("/"):
        findings.append(
            f"{where}: scenario {route!r} opens {target!r}; {ORIGIN} must be followed by an absolute path"
        )
        return route
    if not shape_matches(route, path_part):
        findings.append(
            f"{where}: scenario {route!r}: the navigation path {path_part!r} does not match the pattern"
        )

    lowered = [text.lower() for _keyword, text, _line in scenario["steps"]]
    positive = any(text.startswith(POSITIVE_PREFIXES) for text in lowered)
    negative = any(text.startswith(NEGATIVE_PREFIXES) for text in lowered)
    if not positive or not negative:
        findings.append(
            f"{where}: scenario {route!r} has no observable outcome (positive={positive}, negative={negative})"
        )
    if route not in patterns:
        message = f"{where}: orphan @route={route} — the record does not carry that route"
        if ALLOW_ORPHANS:
            print(f"note: {message}")
        else:
            findings.append(message)
    return route


def load_json_path(spec: str, what: str) -> object:
    """Read a JSON file the action mode depends on; a missing subject is exit 2."""
    try:
        return json.loads(Path(spec).read_text(encoding="utf-8"))
    except OSError as error:
        raise Failure(f"cannot read the {what} {spec}: {error}") from error
    except json.JSONDecodeError as error:
        raise Failure(f"the {what} {spec} is not JSON: {error}") from error


def served_population(spec: object) -> list[str]:
    """The served action names, from the spec lock's invocation operations, or fail closed."""
    operations = spec.get("operations") if isinstance(spec, dict) else None
    if not isinstance(operations, dict) or not operations:
        raise Failure("the served spec has no operations; the instrument cannot see its subject")
    names: set[str] = set()
    for key in operations:
        match = INVOCATION_RE.match(key)
        if match is None:
            continue
        name = match.group(1)
        if "/" in name:
            raise Failure(f"the served spec carries a malformed action operation {key!r}")
        names.add(name)
    if not names:
        raise Failure("the served spec carries no action invocations")
    return sorted(names)


def census_population(spec: object) -> list[str]:
    """The frozen action names, or fail closed."""
    rows = spec.get("actions") if isinstance(spec, dict) else None
    if not isinstance(rows, list) or not rows:
        raise Failure("the census has no actions; the instrument cannot see its subject")
    names: list[str] = []
    for row in rows:
        name = row.get("name") if isinstance(row, dict) else None
        if not isinstance(name, str) or not name:
            raise Failure(f"the census carries an action without a name: {row!r}")
        names.append(name)
    duplicates = sorted({name for name in names if names.count(name) > 1})
    if duplicates:
        raise Failure(f"the census repeats an action: {', '.join(duplicates)}")
    return names


def corpus_index(directory: Path, findings: list[str]) -> dict[str, dict]:
    """Index the corpus by `<feature path>::<scenario name>`; a malformed feature is a finding."""
    index: dict[str, dict] = {}
    for path in sorted(directory.glob("*.feature")):
        try:
            scenarios = parse_feature(path)
        except Malformed as error:
            findings.append(f"{error.path}:{error.line}: {error.message}")
            continue
        for scenario in scenarios:
            key = f"{path.as_posix()}::{scenario['name']}"
            if key in index:
                findings.append(f"duplicate scenario {key} in the corpus")
                continue
            index[key] = scenario
    return index


def approved_exclusions(
    rows: list, served: set[str], today: date, findings: list[str]
) -> set[str]:
    """The surfaces a person signed with a reason and an expiry that has not passed."""
    approved: set[str] = set()
    seen: set[str] = set()
    for row in rows:
        if not isinstance(row, dict):
            findings.append(f"exclusion row is not an object: {row!r}")
            continue
        surface = row.get("surface")
        if not isinstance(surface, str) or not surface:
            findings.append(f"exclusion row without a surface: {row!r}")
            continue
        if surface in seen:
            findings.append(f"duplicate exclusion for {surface}")
            continue
        seen.add(surface)
        if surface not in served:
            findings.append(f"orphan exclusion {surface}: the served spec does not carry that action")
        valid = True
        for field in ("signer", "reason"):
            value = row.get(field)
            if not isinstance(value, str) or not value.strip():
                findings.append(f"exclusion {surface}: no {field}; a person signs an exclusion")
                valid = False
        disposition = row.get("disposition")
        if not isinstance(disposition, str) or not disposition.strip():
            findings.append(f"exclusion {surface}: no disposition")
            valid = False
        expires = row.get("expires")
        parsed = None
        if isinstance(expires, str):
            try:
                parsed = date.fromisoformat(expires)
            except ValueError:
                parsed = None
        if parsed is None:
            findings.append(f"exclusion {surface}: expires {expires!r} is not an ISO date")
            valid = False
        elif parsed < today:
            findings.append(f"exclusion {surface}: expired on {expires} (today {today.isoformat()})")
            valid = False
        if valid:
            approved.add(surface)
    return approved


def check_actions(args: argparse.Namespace) -> int:
    """The `--actions` pass: every served action reaches a step or an approved exclusion."""
    if not args.served:
        print("walk-grounding: --actions needs --served <path>", file=sys.stderr)
        return 2
    try:
        served = served_population(load_json_path(args.served, "served spec"))
        census = census_population(load_json_path(args.census, "census"))
        map_spec = load_json_path(args.action_map, "action map")
        exemption_spec = load_json_path(args.exemptions, "exclusions")
    except Failure as error:
        print(f"walk-grounding: {error}", file=sys.stderr)
        return 2
    grants = map_spec.get("grants") if isinstance(map_spec, dict) else None
    if not isinstance(grants, list):
        print("walk-grounding: the action map has no grants list", file=sys.stderr)
        return 2
    rows = exemption_spec.get("exemptions") if isinstance(exemption_spec, dict) else None
    if not isinstance(rows, list):
        print("walk-grounding: the exclusions file has no exemptions list", file=sys.stderr)
        return 2

    directory = Path(args.features)
    if not directory.is_dir():
        print(f"walk-grounding: the feature directory {directory} does not exist", file=sys.stderr)
        return 2
    if not sorted(directory.glob("*.feature")):
        print(f"walk-grounding: no .feature files under {directory}", file=sys.stderr)
        return 2

    findings: list[str] = []
    scenarios = corpus_index(directory, findings)
    served_set = set(served)
    census_set = set(census)
    for name in served:
        if name not in census_set:
            findings.append(f"served action {name} is not in the census")
    for name in census:
        if name not in served_set:
            findings.append(f"census action {name} is not in the served spec")

    granted: dict[str, str] = {}
    for number, grant in enumerate(grants, 1):
        where = f"grant {number}"
        if not isinstance(grant, dict):
            findings.append(f"{where}: not an object")
            continue
        key = grant.get("scenario")
        step = grant.get("step")
        names = grant.get("actions")
        if not isinstance(key, str) or "::" not in key:
            findings.append(f"{where}: scenario must be '<feature path>::<scenario name>', got {key!r}")
            continue
        if not isinstance(step, str) or not step.strip():
            findings.append(f"{where}: no step")
            continue
        if (
            not isinstance(names, list)
            or not names
            or any(not isinstance(name, str) or not name for name in names)
        ):
            findings.append(f"{where}: actions must be a non-empty list of names")
            continue
        scenario = scenarios.get(key)
        if scenario is None:
            findings.append(f"{where}: scenario {key!r} is not in the corpus")
        else:
            texts = [text for _keyword, text, _line in scenario["steps"]]
            if step.strip() not in texts:
                findings.append(f"{where}: scenario {key!r} carries no step {step!r}")
        for name in names:
            if name not in served_set:
                findings.append(
                    f"{where}: orphan grant {name} — the served spec does not carry that action"
                )
                continue
            if name in granted:
                findings.append(f"duplicate grant for {name}: {granted[name]} and {where}")
                continue
            granted[name] = where

    approved = approved_exclusions(rows, served_set, date.today(), findings)
    ungrounded = [name for name in served if name not in granted and name not in approved]
    for name in ungrounded:
        findings.append(
            f"app-only action {name}: no committed scenario step and no approved exclusion"
        )

    result = {
        "actions_total": len(served),
        "census_total": len(census),
        "grants": len(grants),
        "grounded_by_step": len(granted),
        "grounded_by_exclusion": sum(
            1 for name in served if name in approved and name not in granted
        ),
        "app_only": len(ungrounded),
        "findings": findings,
    }
    if args.json:
        print(json.dumps(result, indent=2))
    elif findings:
        for finding in findings:
            print(f"walk-grounding: {finding}", file=sys.stderr)
    else:
        print(
            f"walk-grounding: {len(served)} actions grounded across {len(scenarios)} scenarios "
            f"({result['grounded_by_step']} by scenario step, "
            f"{result['grounded_by_exclusion']} by approved exclusion); 0 app-only"
        )
    return 1 if findings else 0


def check_evidence(args: argparse.Namespace) -> int:
    """The `--evidence` pass: every corpus scenario carries a run id, a result and its artefacts."""
    directory = Path(args.features)
    if not directory.is_dir():
        print(f"walk-grounding: the feature directory {directory} does not exist", file=sys.stderr)
        return 2
    if not sorted(directory.glob("*.feature")):
        print(f"walk-grounding: no .feature files under {directory}", file=sys.stderr)
        return 2
    findings: list[str] = []
    corpus = corpus_index(directory, findings)
    evidence = Path(args.require_run)
    try:
        record = load_json_path(str(evidence / "walk-evidence.json"), "walk evidence")
    except Failure as error:
        print(f"walk-grounding: {error}", file=sys.stderr)
        return 2
    if not isinstance(record, dict):
        print(f"walk-grounding: the walk evidence is not an object", file=sys.stderr)
        return 2
    target = record.get("target")
    origin = target.get("origin") if isinstance(target, dict) else None
    if not isinstance(origin, str) or not origin:
        findings.append("the record names no target origin; a run without its target is not evidence")
    if record.get("complete") is not True:
        findings.append("the record is incomplete: the corpus stopped before its end")
    rows = record.get("scenarios")
    if not isinstance(rows, list):
        print("walk-grounding: the walk evidence has no scenarios list", file=sys.stderr)
        return 2

    def inside(spec: object) -> Path | None:
        """An evidence-relative artefact path, refused when it escapes the directory."""
        if not isinstance(spec, str) or not spec:
            return None
        try:
            path = (evidence / spec).resolve()
            path.relative_to(evidence.resolve())
        except (OSError, ValueError):
            return None
        return path

    recorded: dict[str, dict] = {}
    for row in rows:
        if not isinstance(row, dict):
            findings.append(f"evidence row is not an object: {row!r}")
            continue
        key = row.get("scenario")
        if not isinstance(key, str) or "::" not in key:
            findings.append(f"evidence row carries no '<feature path>::<scenario name>' key: {row!r}")
            continue
        if key in recorded:
            findings.append(f"duplicate evidence row for {key}")
            continue
        recorded[key] = row

    passed = failed = unavailable = 0
    for key, scenario in corpus.items():
        row = recorded.get(key)
        if row is None:
            findings.append(f"{key}: no run id and result — the scenario was never recorded")
            unavailable += 1
            continue
        result = row.get("result")
        if result == "unavailable":
            reason = row.get("reason")
            if not isinstance(reason, str) or not reason.strip():
                findings.append(f"{key}: recorded unavailable without the exact reason")
            if args.require_run:
                findings.append(
                    f"{key}: no run id and result — unavailable: {reason or 'no reason recorded'}"
                )
            unavailable += 1
            continue
        if result not in ("passed", "failed"):
            findings.append(f"{key}: result {result!r} is not passed, failed or unavailable")
            unavailable += 1
            continue
        run_id = row.get("run_id")
        if not isinstance(run_id, str) or not run_id:
            findings.append(f"{key}: carries no run id")
            unavailable += 1
            continue
        report_spec = row.get("report")
        report_path = inside(report_spec)
        if report_path is None:
            findings.append(f"{key}: carries no report artefact under the evidence directory")
            unavailable += 1
            continue
        try:
            report = json.loads(report_path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            findings.append(f"{key}: the report {report_spec} cannot be read: {error}")
            unavailable += 1
            continue
        rows_in_report = report.get("scenarios") if isinstance(report, dict) else None
        entry = None
        if isinstance(rows_in_report, list):
            name = key.split("::", 1)[1]
            entry = next(
                (candidate for candidate in rows_in_report
                 if isinstance(candidate, dict) and candidate.get("name") == name),
                None,
            )
        if entry is None:
            findings.append(f"{key}: the report {report_spec} carries no scenario with that name")
            unavailable += 1
            continue
        reported = entry.get("status")
        if reported != result:
            findings.append(
                f"{key}: the record says {result} but the report says {reported!r}"
            )
        if result == "passed":
            passed += 1
            continue
        failed += 1
        steps = entry.get("steps") if isinstance(entry.get("steps"), list) else []
        failed_steps = [
            step for step in steps
            if isinstance(step, dict) and step.get("status") == "failed"
        ]
        if not failed_steps or not any(
            isinstance(step.get("detail"), str) and step["detail"].strip() for step in failed_steps
        ):
            findings.append(
                f"{key}: a failed scenario must name its failing step and the observed state"
            )
        # The report names the trace the executor wrote in its output directory, which the job
        # may not publish (media.run_gherkin declares report.json only). The record carries a
        # trace only when that artefact was downloaded; validate it when it is carried.
        trace_spec = row.get("trace")
        if trace_spec is not None:
            trace_path = inside(trace_spec)
            if trace_path is None:
                findings.append(
                    f"{key}: the record carries trace {trace_spec!r} but it is not an artefact under the evidence directory"
                )
            elif not trace_path.is_file():
                findings.append(f"{key}: the trace {trace_spec} does not exist")
    for key in recorded:
        if key not in corpus:
            findings.append(f"{key}: evidence for a scenario the corpus does not carry")

    without_run = unavailable if args.require_run else 0
    if args.json:
        print(json.dumps({
            "scenarios_total": len(corpus),
            "recorded": len(recorded),
            "passed": passed,
            "failed": failed,
            "unavailable": unavailable,
            "without_run": without_run,
            "findings": findings,
        }, indent=2))
    elif findings:
        for finding in findings:
            print(f"walk-grounding: {finding}", file=sys.stderr)
    else:
        print(
            f"walk-evidence: {len(corpus)} scenarios recorded ({passed} passed, "
            f"{failed} failed with their artefacts, {unavailable} unavailable); "
            f"{without_run} without a run id and result"
        )
    return 1 if findings else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Ground every walk route, and every served action, in a committed Gherkin scenario."
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--routes", action="store_true", help="check the route population")
    mode.add_argument("--actions", action="store_true", help="check the served action population")
    mode.add_argument(
        "--evidence", action="store_true", help="check the executed-evidence record (--require-run)"
    )
    parser.add_argument("--record", help="coverage record path or <ref>:<path> (--routes)")
    parser.add_argument(
        "--require-run",
        metavar="DIR",
        help="the evidence directory; every corpus scenario must carry a run id and result",
    )
    parser.add_argument("--served", help="served spec lock path (--actions)")
    parser.add_argument(
        "--census", default=DEFAULT_CENSUS, help=f"frozen action census (default: {DEFAULT_CENSUS})"
    )
    parser.add_argument(
        "--map",
        dest="action_map",
        default=DEFAULT_ACTION_MAP,
        help=f"action-to-step map (default: {DEFAULT_ACTION_MAP})",
    )
    parser.add_argument(
        "--exemptions",
        default=DEFAULT_EXEMPTIONS,
        help=f"signed exclusions (default: {DEFAULT_EXEMPTIONS})",
    )
    parser.add_argument(
        "--features",
        default="apps/walk/features",
        help="feature directory (default: apps/walk/features)",
    )
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument(
        "--allow-orphans",
        action="store_true",
        help="print a scenario for a route outside the record as a note, not a finding",
    )
    args = parser.parse_args(argv)
    global ALLOW_ORPHANS
    ALLOW_ORPHANS = args.allow_orphans

    if args.actions:
        return check_actions(args)
    if args.evidence:
        if not args.require_run:
            parser.error("--evidence needs --require-run <dir>")
        return check_evidence(args)
    if args.require_run:
        parser.error("--require-run belongs to --evidence")
    if not args.record:
        parser.error("--routes needs --record <path or ref:path>")

    try:
        record = resolve_record(args.record)
        patterns = record_patterns(record)
    except Failure as error:
        print(f"walk-grounding: {error}", file=sys.stderr)
        return 2

    directory = Path(args.features)
    if not directory.is_dir():
        print(f"walk-grounding: the feature directory {directory} does not exist", file=sys.stderr)
        return 2
    files = sorted(directory.glob("*.feature"))
    if not files:
        print(f"walk-grounding: no .feature files under {directory}", file=sys.stderr)
        return 2

    findings: list[str] = []
    seen: dict[str, str] = {}
    scenarios_total = 0
    for path in files:
        try:
            scenarios = parse_feature(path)
        except Malformed as error:
            findings.append(f"{error.path}:{error.line}: {error.message}")
            continue
        for scenario in scenarios:
            scenarios_total += 1
            route = check_scenario(path, scenario, patterns, findings)
            if route is None:
                continue
            where = f"{path}:{scenario['line']}"
            if route in seen:
                findings.append(
                    f"duplicate @route={route} at {where} and {seen[route]}"
                )
            else:
                seen[route] = where

    for pattern in patterns:
        if pattern not in seen:
            findings.append(f"unmapped route {pattern}: no scenario carries @route={pattern}")

    result = {
        "routes_total": len(patterns),
        "scenarios_total": scenarios_total,
        "grounded": len(seen),
        "findings": findings,
    }
    if args.json:
        print(json.dumps(result, indent=2))
    elif findings:
        for finding in findings:
            print(f"walk-grounding: {finding}", file=sys.stderr)
    else:
        print(
            f"walk-grounding: {len(patterns)} routes grounded across {len(files)} feature "
            f"files ({scenarios_total} scenarios); 0 unmapped"
        )
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
