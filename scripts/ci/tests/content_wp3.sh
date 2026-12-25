#!/usr/bin/env bash
# content_wp3.sh — CONTENT WP3 (conveyor#2942) browser QA and sandboxed build/verify static truth.
#
# Scenario contentwp3.1  browser QA runs across the viewport matrix and records evidence
# Scenario contentwp3.2  the QA report records checks and refuses pass on blocking defects
# Scenario contentwp3.3  delivery refuses a QA report for a different page plan sha or commit
# Scenario contentwp3.4  build and verify runs only a repository-admin profile in the sandbox
# Scenario contentwp3.5  build verify returns a bounded report and changed build outputs
#
# The scenario ids bind to the single Rust integration test file that carries each tag; this
# harness cross-checks the actions, modules, tests and refusal strings and does not duplicate the
# tag declarations (a second file carrying an id would break the one-file binding rule).
#
# Usage: bash scripts/ci/tests/content_wp3.sh [contentwp3.1 … contentwp3.5]
#        (no argument checks every scenario)
#
# Offline only: no network, no gh, no compile, no database. The Rust integration tests run in
# the PR's checks shard; this harness binds each scenario id to its named test target and checks
# the action declarations and source markers in both directions, including mutated fixture copies
# proving that a removed id, test, action or marker fails.
#
# The shared registry mirror `docs/design/data/actions.json` is owned by the repository-wide
# registry sequencing: a WP3 action declared in source but absent from the mirror is reported as
# `note:` unless CONTENT_WP3_REQUIRE_REGISTRY=1, while a mirror entry naming an undeclared WP3
# action always fails.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|contentwp3.1|contentwp3.2|contentwp3.3|contentwp3.4|contentwp3.5) ;;
  *) echo "content_wp3: unknown scenario: $only" >&2; exit 2 ;;
esac

python3 -I - "$ROOT" "$only" <<'PY'
import json
import os
import pathlib
import re
import shutil
import sys
import tempfile

root = pathlib.Path(sys.argv[1])
only = sys.argv[2] if len(sys.argv) > 2 else ""

WP3_ACTIONS = ["media.qa_page", "content.qa_record", "content.build_verify"]

SCENARIOS = {
    "contentwp3.1": {
        "file": "content_qa.rs",
        "test": "qa_page_runner_viewport_matrix",
        "actions": ["media.qa_page"],
        "extra_tests": [("apps/media/tests/qa_page.rs", "viewport_matrix_report")],
        "markers": [
            ("apps/media/src/browser/qa_page.rs", "media.qa_page"),
            ("apps/media/src/browser/qa_page.rs", "LaunchLock"),
            ("apps/media/src/browser/qa_page.rs", "Session::launch"),
            ("apps/media/src/browser/qa_page.rs", "allow_network"),
            ("apps/media/src/browser/qa_page.rs", "remote_url_not_allowed"),
            ("apps/media/src/browser/qa_page.rs", "horizontal_overflow"),
            ("apps/media/src/browser/qa_page.rs", "console_errors"),
            ("apps/media/src/browser/qa_page.rs", "failed_assets"),
            ("apps/media/src/browser/qa_page.rs", "anchors"),
            ("apps/media/src/browser/qa_page.rs", "internal_links"),
            ("apps/media/src/browser/qa_page.rs", "click_through"),
            ("apps/media/src/browser/qa_page.rs", "legibility"),
            ("apps/media/src/browser/qa_page.rs", "min_body_font_px"),
            ("apps/media/src/browser/qa_page.rs", "report.json"),
            ("apps/media/src/browser/qa_page.rs", "screenshots.zip"),
            ("apps/media/src/browser/qa_page.rs", "MAX_PAGES"),
            ("apps/media/src/browser/qa_page.rs", "MAX_VIEWPORTS"),
            ("apps/media/src/browser/qa_page.rs", "MAX_SCREENSHOTS_ZIP_BYTES"),
            ("apps/media/src/browser/cdp.rs", "pub fn take_events"),
            ("apps/media/src/browser/mod.rs", "pub mod qa_page;"),
            ("apps/media/src/browser/mod.rs", "qa_page::KIND =>"),
        ],
        "test_markers": [
            "media.qa_page",
            "remote_url_not_allowed",
            "allow_network",
            "viewport",
            "click_through",
            "page_cap_exceeded",
            "viewport_cap_exceeded",
            "MAX_SCREENSHOTS_ZIP_BYTES",
            "report.json",
            "screenshots.zip",
        ],
    },
    "contentwp3.2": {
        "file": "content_qa.rs",
        "test": "qa_report_and_gate",
        "actions": ["media.qa_page", "content.qa_record"],
        "markers": [
            ("crates/actions/src/content/qa.rs", "content.qa_report/1"),
            ("crates/actions/src/content/qa.rs", "content.qa_record"),
            ("crates/actions/src/content/qa.rs", "qa_blocking_check_failed"),
            ("crates/actions/src/content/qa.rs", "page_plan_sha"),
            ("crates/actions/src/content/qa.rs", "source_commit"),
            ("crates/actions/src/content/qa.rs", "report.json"),
            ("crates/actions/src/content/qa.rs", "screenshots.zip"),
            ("crates/actions/src/content/qa.rs", "delivery_eligible"),
            ("crates/actions/src/content/qa.rs", "blocking"),
        ],
        "test_markers": [
            "content.qa_record",
            "content.qa_report/1",
            "qa_blocking_check_failed",
            "page_plan_sha",
            "source_commit",
            "report.json",
            "screenshots.zip",
            "viewports",
            "profile",
            "checks",
            "status",
            "delivery_eligible",
        ],
    },
    "contentwp3.3": {
        "file": "content_qa.rs",
        "test": "qa_plan_sha_gate",
        "actions": ["content.qa_record"],
        "markers": [
            ("crates/actions/src/content/qa.rs", "qa_gate_tx"),
            ("crates/actions/src/content/qa.rs", "qa_report_not_passing"),
            ("crates/actions/src/content/qa.rs", "stale or different page_plan_sha"),
            ("crates/actions/src/content/qa.rs", "stale or different source_commit"),
            ("crates/actions/src/content/qa.rs", "delivery eligibility: false"),
            ("crates/actions/src/content/delivery.rs", "qa_report_not_passing"),
        ],
        "test_markers": [
            "qa_gate_tx",
            "qa_report_not_passing",
            "page_plan_sha",
            "source_commit",
            "delivery_eligible",
            "delivery eligibility: false",
            "stale",
        ],
    },
    "contentwp3.4": {
        "file": "content_build_verify.rs",
        "test": "sandbox_profile_only",
        "actions": ["content.build_verify"],
        "markers": [
            ("crates/actions/src/content/build_verify.rs", "content.build_verify"),
            ("crates/actions/src/content/build_verify.rs", "content_build_profiles"),
            ("crates/actions/src/content/build_verify.rs", "read_only_fetch"),
            ("crates/actions/src/content/build_verify.rs", "write_token"),
            ("crates/actions/src/content/build_verify.rs", "egress"),
            ("crates/actions/src/content/build_verify.rs", "non_root"),
            ("crates/actions/src/content/build_verify.rs", "arbitrary_command_refused"),
            ("crates/actions/src/content/build_verify.rs", "unknown_runner_kind"),
            ("crates/actions/src/content/build_verify.rs", "permanent"),
            ("crates/actions/src/content/build_verify.rs", "local_cargo_compile_refused"),
            ("crates/actions/src/content/build_verify.rs", "preflight.yml"),
            ("crates/actions/src/content/build_verify.rs", "github_hosted_preflight"),
            ("crates/actions/src/content/build_verify.rs", "cpu_millis"),
            ("crates/actions/src/content/build_verify.rs", "memory_bytes"),
            ("crates/actions/src/content/build_verify.rs", "wall_secs"),
            ("crates/actions/src/content/build_verify.rs", "max_output_bytes"),
        ],
        "test_markers": [
            "content.build_verify",
            "read_only_fetch",
            "write_token",
            "egress",
            "non_root",
            "arbitrary_command_refused",
            "unknown_runner_kind",
            "permanent",
            "local_cargo_compile_refused",
            "preflight.yml",
            "github_hosted_preflight",
            "cpu_millis",
            "memory_bytes",
            "wall_secs",
            "max_output_bytes",
            "profile_not_configured",
        ],
    },
    "contentwp3.5": {
        "file": "content_build_verify.rs",
        "test": "report_and_changed_outputs",
        "actions": ["content.build_verify"],
        "markers": [
            ("crates/actions/src/content/build_verify.rs", "report.json"),
            ("crates/actions/src/content/build_verify.rs", "build_verified"),
            ("crates/actions/src/content/build_verify.rs", "changed_files"),
            ("crates/actions/src/content/build_verify.rs", "document_id"),
            ("crates/actions/src/content/build_verify.rs", "artifacts"),
            ("crates/actions/src/content/build_verify.rs", "exit_code"),
            ("crates/actions/src/content/build_verify.rs", "tail"),
            ("crates/actions/src/content/build_verify.rs", "build_verify_failed"),
            ("crates/actions/src/content/build_verify.rs", "protected_path"),
            ("crates/actions/src/content/build_verify.rs", "output_cap_exceeded"),
            ("crates/actions/src/content/build_verify.rs", "delivery_build_gate"),
            ("crates/actions/src/content/build_verify.rs", "complete_build_verify_tx"),
        ],
        "test_markers": [
            "complete_build_verify_tx",
            "build_verified",
            "report.json",
            "changed_files",
            "document_id",
            "artifacts",
            "exit_code",
            "tail",
            "delivery_build_gate",
            "build_verify_failed",
            "protected_path",
            "output_cap_exceeded",
            "unexpected_command",
        ],
    },
}
ORDER = [f"contentwp3.{n}" for n in range(1, 6)]


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def declared_actions(root: pathlib.Path) -> dict[str, list[str]]:
    """action name -> source paths that declare it with #[crate::action(...)]."""
    found: dict[str, list[str]] = {}
    base = root / "crates" / "actions" / "src"
    if not base.is_dir():
        return found
    for path in sorted(base.rglob("*.rs")):
        text = read(path)
        for match in re.finditer(r'name\s*=\s*"([a-z0-9_.]+)"', text):
            name = match.group(1)
            found.setdefault(name, []).append(str(path.relative_to(root)))
    return found


def actions_dump(root: pathlib.Path) -> list[str]:
    path = root / "docs" / "design" / "data" / "actions.json"
    if not path.is_file():
        return []
    document = json.loads(read(path))
    return [name for name in document.get("actions", []) if isinstance(name, str)]


def check_scenario(root: pathlib.Path, scenario: str) -> list[str]:
    failures: list[str] = []
    spec = SCENARIOS[scenario]
    test_path = root / "crates" / "actions" / "tests" / spec["file"]
    test_source = ""
    if not test_path.is_file():
        failures.append(f"{scenario}: missing test file crates/actions/tests/{spec['file']}")
    else:
        test_source = read(test_path)
        test_fn = spec["test"]
        if not re.search(r"fn\s+" + re.escape(test_fn) + r"\s*\(", test_source):
            failures.append(f"{scenario}: test fn {spec['file']}::{test_fn} is missing")
        else:
            before = test_source[: test_source.find(f"fn {test_fn}")]
            window = before[-2500:]
            if not re.search(r"#\[(?:tokio::)?test[^\]]*\]", window):
                failures.append(
                    f"{scenario}: {spec['file']}::{test_fn} is not a #[test]/#[tokio::test]"
                )
        if not re.search(r"@verify=" + re.escape(scenario) + r"\b", test_source):
            failures.append(f"{scenario}: {spec['file']} carries no @verify={scenario} tag")
        for marker in spec.get("test_markers", []):
            if marker not in test_source:
                failures.append(f"{scenario}: {spec['file']} lacks assertion marker {marker!r}")
        for action in spec.get("actions", []):
            if action not in test_source:
                failures.append(
                    f"{scenario}: test {spec['file']} does not execution-reference {action}"
                )
    for extra_file, fn in spec.get("extra_tests", []):
        extra_path = root / extra_file
        if not extra_path.is_file():
            failures.append(f"{scenario}: missing test file {extra_file}")
        elif not re.search(r"fn\s+" + re.escape(fn) + r"\s*\(", read(extra_path)):
            failures.append(f"{scenario}: required test {extra_file}::{fn} is missing")
        if extra_path.is_file() and re.search(
            r"@verify=contentwp3\.[0-9]+", read(extra_path)
        ):
            failures.append(
                f"{scenario}: {extra_file} carries a contentwp3 @verify tag; the tag belongs to the actions test file"
            )
    declared = declared_actions(root)
    for action in spec.get("actions", []):
        if action not in declared:
            failures.append(f"{scenario}: action {action} is not declared by a #[crate::action]")
    for relative, marker in spec.get("markers", []):
        path = root / relative
        if not path.is_file():
            failures.append(f"{scenario}: missing {relative}")
        elif marker not in read(path):
            failures.append(f"{scenario}: {relative} lacks required marker {marker!r}")
    return failures


def global_failures(root: pathlib.Path, notes: list[str]) -> list[str]:
    failures: list[str] = []
    declared = declared_actions(root)
    dump = set(actions_dump(root))
    strict = os.environ.get("CONTENT_WP3_REQUIRE_REGISTRY") == "1"
    for name in WP3_ACTIONS:
        if name not in declared:
            failures.append(
                f"global: WP3 action {name} is not declared by any #[crate::action]"
            )
        if name in dump and name not in declared:
            failures.append(f"global: {name} is in actions.json but declared nowhere in crates/actions/src")
        if name not in dump and name in declared:
            if strict:
                failures.append(f"global: {name} is declared in source but absent from actions.json")
            else:
                notes.append(
                    f"{name} is declared in source; the shared registry mirror docs/design/data/actions.json update is pending (registry sequencing)"
                )
    # Scenario bindings both directions: every @verify=contentwp3.* tag is a known scenario in
    # its expected file, and every known scenario has its tag.
    tests_dir = root / "crates" / "actions" / "tests"
    if tests_dir.is_dir():
        for path in sorted(tests_dir.glob("*.rs")):
            text = read(path)
            for match in re.finditer(r"@verify=(contentwp3\.[0-9]+)\b", text):
                scenario = match.group(1)
                if scenario not in SCENARIOS:
                    failures.append(f"global: unknown verify id {scenario} in {path.name}")
                elif path.name != SCENARIOS[scenario]["file"]:
                    failures.append(
                        f"global: {scenario} is tagged in {path.name}, expected {SCENARIOS[scenario]['file']}"
                    )
        for scenario, spec in SCENARIOS.items():
            path = tests_dir / spec["file"]
            if path.is_file() and not re.search(
                r"@verify=" + re.escape(scenario) + r"\b", read(path)
            ):
                failures.append(f"global: {spec['file']} carries no @verify={scenario} tag")
    app_test = root / "apps" / "media" / "tests" / "qa_page.rs"
    if app_test.is_file() and re.search(r"@verify=contentwp3\.[0-9]+", read(app_test)):
        failures.append(
            "global: apps/media/tests/qa_page.rs carries a contentwp3 @verify tag; the one-file binding belongs to crates/actions/tests/content_qa.rs"
        )
    return failures


def run_on_tree(root: pathlib.Path, selected: str) -> tuple[list[str], list[str], list[str]]:
    notes: list[str] = []
    failures = global_failures(root, notes)
    ok: list[str] = []
    for scenario in ORDER:
        if selected and scenario != selected:
            continue
        scenario_failures = check_scenario(root, scenario)
        if scenario_failures:
            failures.extend(scenario_failures)
        else:
            ok.append(scenario)
    return ok, failures, notes


FIXTURE_FILES = [
    "docs/design/data/actions.json",
    "apps/media/tests/qa_page.rs",
    "crates/actions/tests/content_qa.rs",
    "crates/actions/tests/content_build_verify.rs",
]
FIXTURE_DIRS = [
    "crates/actions/src/content",
    "apps/media/src/browser",
]


def copy_fixture_tree(source: pathlib.Path, target: pathlib.Path) -> None:
    for relative in FIXTURE_DIRS:
        src = source / relative
        dst = target / relative
        if src.is_dir():
            shutil.copytree(src, dst)
    for relative in FIXTURE_FILES:
        src = source / relative
        dst = target / relative
        dst.parent.mkdir(parents=True, exist_ok=True)
        if src.is_file():
            shutil.copy2(src, dst)


def negative_fixtures(source: pathlib.Path) -> list[str]:
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "base"
        copy_fixture_tree(source, base)
        cases = []

        def mutate_tree(label: str, relative: str, transform, expected: str) -> None:
            target = pathlib.Path(tmp) / label
            if target.exists():
                shutil.rmtree(target)
            shutil.copytree(base, target)
            path = target / relative
            if not path.exists():
                failures.append(f"fixture {label}: missing {relative}")
                return
            path.write_text(transform(read(path)), encoding="utf-8")
            cases.append((label, target, expected))

        mutate_tree(
            "media-action-renamed",
            "crates/actions/src/content/qa.rs",
            lambda text: text.replace('name = "media.qa_page"', 'name = "media.qa_page_removed"'),
            "media.qa_page",
        )
        mutate_tree(
            "qa-record-action-renamed",
            "crates/actions/src/content/qa.rs",
            lambda text: text.replace(
                'name = "content.qa_record"', 'name = "content.qa_record_removed"'
            ),
            "content.qa_record",
        )
        mutate_tree(
            "build-action-renamed",
            "crates/actions/src/content/build_verify.rs",
            lambda text: text.replace(
                'name = "content.build_verify"', 'name = "content.build_verify_removed"'
            ),
            "content.build_verify",
        )
        mutate_tree(
            "test-fn-removed",
            "crates/actions/tests/content_qa.rs",
            lambda text: text.replace("fn qa_report_and_gate(", "fn removed_qa_report_and_gate("),
            "qa_report_and_gate",
        )
        mutate_tree(
            "verify-tag-removed",
            "crates/actions/tests/content_qa.rs",
            lambda text: text.replace("@verify=" + "contentwp3.2", "@verify=removed"),
            "contentwp3.2",
        )
        mutate_tree(
            "unknown-verify-tag",
            "crates/actions/tests/content_build_verify.rs",
            lambda text: text + "\n// @verify=" + "contentwp3.99\n",
            "contentwp3.99",
        )
        mutate_tree(
            "schema-marker-changed",
            "crates/actions/src/content/qa.rs",
            lambda text: text.replace("content.qa_report/1", "content.qa_report/0"),
            "content.qa_report/1",
        )
        mutate_tree(
            "refusal-string-changed",
            "crates/actions/src/content/build_verify.rs",
            lambda text: text.replace("arbitrary_command_refused", "removed_refusal"),
            "arbitrary_command_refused",
        )
        mutate_tree(
            "browser-module-unregistered",
            "apps/media/src/browser/mod.rs",
            lambda text: text.replace("pub mod qa_page;", "pub mod removed_qa;"),
            "pub mod qa_page;",
        )
        mutate_tree(
            "browser-dispatch-removed",
            "apps/media/src/browser/mod.rs",
            lambda text: text.replace("qa_page::KIND =>", "removed::KIND =>"),
            "qa_page::KIND =>",
        )
        mutate_tree(
            "cdp-events-removed",
            "apps/media/src/browser/cdp.rs",
            lambda text: text.replace("pub fn take_events", "pub fn removed_events"),
            "pub fn take_events",
        )
        mutate_tree(
            "app-test-fn-removed",
            "apps/media/tests/qa_page.rs",
            lambda text: text.replace(
                "fn viewport_matrix_report(", "fn removed_viewport_matrix_report("
            ),
            "viewport_matrix_report",
        )
        removed_target = pathlib.Path(tmp) / "test-file-removed"
        shutil.copytree(base, removed_target)
        removed = removed_target / "crates" / "actions" / "tests" / "content_build_verify.rs"
        if removed.exists():
            removed.unlink()
        cases.append(("test-file-removed", removed_target, "missing test file"))

        for label, target, expected in cases:
            _ok, issues, _notes = run_on_tree(target, "")
            joined = "\n".join(issues)
            if not issues:
                failures.append(
                    f"fixture {label}: mutated tree was accepted (expected failure naming {expected!r})"
                )
            elif expected not in joined:
                failures.append(
                    f"fixture {label}: refusal did not name {expected!r}: {issues[:3]}"
                )
    return failures


def main() -> int:
    ok, failures, notes = run_on_tree(root, only)
    fixture_failures = negative_fixtures(root) if not only else []
    failures.extend(fixture_failures)
    for note in notes:
        print(f"note: {note}")
    for scenario in ok:
        print(f"ok: {scenario}")
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    if not only:
        print(f"content_wp3: all {len(ok)} scenarios passed; 13 negative fixtures refused")
    return 0


raise SystemExit(main())
PY
