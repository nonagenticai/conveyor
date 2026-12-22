#!/usr/bin/env bash
# content_wp4.sh — CONTENT WP4 (conveyor#2944) delivery adapters and governance static truth.
#
# Scenario contentwp4.1  the website adapter emits the renderer contract and keeps the W1 seam
# Scenario contentwp4.2  W1's publish seam stays unchanged beside the repo-native adapter
# Scenario contentwp4.3  the adapter contract is pinned to the renderer fixture commit
# Scenario contentwp4.4  the delivery lane claims a branch, commits with bounded retry and adopts
# Scenario contentwp4.5  open PR requires green checks and matching QA and opens one PR, never merges
# Scenario contentwp4.6  status is one bounded read; merge/cleanup are approval-gated
# Scenario contentwp4.7  public link check refuses private or unallowlisted repositories
# Scenario contentwp4.8  a newsletter issue previews and is QA-checked before send
# Scenario contentwp4.9  newsletter send requires distinct approval, consent and suppression
# Scenario contentwp4.10 the video-input pack references every input and renders nothing
#
# The scenario ids bind to the single Rust integration test file that carries each tag; this
# harness cross-checks the actions, registries and fixtures and does not duplicate the tag
# declarations (a second file carrying an id would break the one-file binding rule).
#
# Usage: bash scripts/ci/tests/content_wp4.sh [contentwp4.1 … contentwp4.10]
#        (no argument checks every scenario)
#
# Offline only: no network, no gh, no compile, no database. The Rust integration tests run in
# the PR's checks shard; this harness binds each scenario id to its named test target and checks
# the action declarations, registries and fixture in both directions, including mutated fixture
# copies proving that a removed id, test or action fails.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|contentwp4.1|contentwp4.2|contentwp4.3|contentwp4.4|contentwp4.5|contentwp4.6|contentwp4.7|contentwp4.8|contentwp4.9|contentwp4.10) ;;
  *) echo "content_wp4: unknown scenario: $only" >&2; exit 2 ;;
esac

python3 -I - "$ROOT" "$only" <<'PY'
import json
import pathlib
import re
import shutil
import sys
import tempfile

root = pathlib.Path(sys.argv[1])
only = sys.argv[2] if len(sys.argv) > 2 else ""

# scenario -> named test file, test function, required actions, extra source markers
SCENARIOS = {
    "contentwp4.1": {
        "file": "content_website_adapter.rs",
        "test": "manifest_body_assets_handoff",
        "actions": ["content.page_render"],
        "markers": [
            ("crates/actions/src/content/website_adapter.rs", "homepage_manifest_v1"),
            ("crates/actions/src/content/website_adapter.rs", "manifest_front_matter"),
            ("crates/actions/src/content/website_adapter.rs", "main_body"),
            ("crates/actions/src/content/website_adapter.rs", "page_plan_sha"),
            ("crates/actions/src/content/website_adapter.rs", "verify_page_plan_integrity"),
            ("crates/actions/src/content/website_adapter.rs", "is_protected_path"),
        ],
        "test_markers": ["page_plan_sha", "external_asset"],
    },
    "contentwp4.2": {
        "file": "content_website_adapter.rs",
        "test": "w1_publish_seam_stays_unchanged",
        "actions": [],
        "also": [("w1.rs", "w1_publish_is_gated_and_versioned")],
        "markers": [
            ("crates/actions/src/site/page_spec.rs", "PUBLISH_GATE"),
            ("crates/actions/src/site/page_spec.rs", "site.page_bundle/1"),
            ("crates/actions/tests/w1.rs", "fn w1_publish_is_gated_and_versioned()"),
        ],
        "test_markers": ["site.publish_page", "site.page_spec/1"],
    },
    "contentwp4.3": {
        "file": "content_website_adapter.rs",
        "test": "contract_fixture_pinned_commit",
        "actions": ["content.page_render"],
        "fixture": "crates/actions/tests/fixtures/content/renderer_contract.json",
        "test_markers": ["harness_request", "RENDERER_FIXTURE_COMMIT"],
    },
    "contentwp4.4": {
        "file": "content_delivery.rs",
        "test": "commit_adopts_plan_bounded_retry",
        "actions": ["content.page_commit"],
        "markers": [
            ("crates/actions/src/content/delivery.rs", "protected_path"),
            ("crates/actions/src/content/delivery.rs", "merged_index_blob_sha"),
            ("crates/actions/src/content/delivery.rs", "index_entry_unbounded"),
        ],
        "test_markers": ["non_fast_forward", "adopted", "content.page_commit", "protected_path", "plan_integrity_failed"],
    },
    "contentwp4.5": {
        "file": "content_delivery.rs",
        "test": "build_verify_one_pr_no_merge",
        "actions": ["content.page_open_pr"],
        "markers": [
            ("crates/actions/src/content/delivery.rs", "public_link_check_failed"),
            ("crates/actions/src/content/delivery.rs", "delivery_gate_target"),
            ("crates/actions/src/content/delivery.rs", "list_pulls_for_branch"),
        ],
        "test_markers": ["checks_not_ok", "qa_report_not_passing", "adopted_plan_changed", "Closes #2944", "server_owned_meta"],
    },
    "contentwp4.6": {
        "file": "content_delivery.rs",
        "test": "status_approval_merge_cleanup",
        "actions": ["content.page_status", "content.page_merge", "content.page_cleanup"],
        "markers": [
            ("crates/actions/src/content/delivery.rs", "delivery_integrity_failed"),
            ("crates/actions/src/content/delivery.rs", "approval_not_human"),
            ("crates/actions/src/content/delivery.rs", "tenant_github_read_tx"),
        ],
        "test_markers": ["bounded", "self_approved", "merge_queue", "content.page_cleanup", "delivery_integrity_failed"],
    },
    "contentwp4.7": {
        "file": "content_public_links.rs",
        "test": "public_non_fork_allowlisted",
        "actions": ["content.public_link_check"],
        "markers": [
            ("crates/actions/src/content/public_links.rs", "private_repository"),
            ("crates/actions/src/content/public_links.rs", "fork_repository"),
            ("crates/actions/src/content/public_links.rs", "license_not_allowlisted"),
            ("crates/actions/src/content/public_links.rs", "disallowed_host"),
            ("crates/actions/src/content/public_links.rs", "repository_not_found"),
            ("crates/actions/src/content/public_links.rs", "allowlist_override_refused"),
        ],
        "test_markers": ["private_repository", "fork_repository", "license_not_allowlisted", "disallowed_host", "repository_not_found", "allowlist_override_refused"],
    },
    "contentwp4.8": {
        "file": "content_newsletter.rs",
        "test": "issue_preview_and_qa",
        "actions": ["content.newsletter_preview"],
        "markers": [
            ("crates/actions/src/content/newsletter.rs", "content.qa_report/1"),
            ("crates/actions/src/content/newsletter.rs", "consent_policy"),
            ("crates/actions/src/content/newsletter.rs", "escape_html_text"),
            ("crates/actions/src/content/newsletter.rs", "prepare_newsletter_issue_tx"),
        ],
        "test_markers": ["newsletter_issue.subject", "content.qa_report/1"],
    },
    "contentwp4.9": {
        "file": "content_newsletter.rs",
        "test": "approval_gated_send_no_transport",
        "actions": ["content.newsletter_send"],
        "markers": [
            ("crates/actions/src/content/newsletter.rs", "email_suppression"),
            ("crates/actions/src/content/newsletter.rs", "email.send"),
            ("crates/actions/src/content/newsletter.rs", "newsletter.recipient_sent"),
            ("crates/actions/src/content/newsletter.rs", "idempotency_key"),
            ("crates/actions/src/content/newsletter.rs", "human_approvers_tx"),
        ],
        "test_markers": ["newsletter_not_approved", "self_approved", "recipient_suppressed"],
    },
    "contentwp4.10": {
        "file": "content_video_inputs.rs",
        "test": "pack_handoff_without_render",
        "actions": ["content.video_input_pack"],
        "markers": [
            ("crates/actions/src/content/video_inputs.rs", "content.video_input_pack/1"),
            ("crates/actions/src/content/video_inputs.rs", "studio.timeline_"),
            ("crates/actions/src/content/video_inputs.rs", "2433, 2738, 2746, 2711, 2935"),
        ],
        "test_markers": ["studio.timeline_create", "adopted_issues", "renders"],
    },
}
ORDER = [f"contentwp4.{n}" for n in range(1, 11)]


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def declared_actions(root: pathlib.Path) -> dict[str, list[str]]:
    """action name -> source paths that declare it with #[crate::action(...)]."""
    found: dict[str, list[str]] = {}
    base = root / "crates" / "actions" / "src"
    for path in sorted(base.rglob("*.rs")):
        text = read(path)
        for match in re.finditer(r'name\s*=\s*"(content\.[a-z0-9_]+)"', text):
            found.setdefault(match.group(1), []).append(str(path.relative_to(root)))
    return found


def actions_dump(root: pathlib.Path) -> list[str]:
    document = json.loads(read(root / "docs" / "design" / "data" / "actions.json"))
    return [name for name in document.get("actions", []) if isinstance(name, str) and name.startswith("content.")]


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
                failures.append(f"{scenario}: {spec['file']}::{test_fn} is not a #[test]/#[tokio::test]")
        if not re.search(r"@verify=" + re.escape(scenario) + r"\b", test_source):
            failures.append(f"{scenario}: {spec['file']} carries no @verify={scenario} tag")
        for marker in spec.get("test_markers", []):
            if marker not in test_source:
                failures.append(f"{scenario}: {spec['file']} lacks assertion marker {marker!r}")
        for action in spec.get("actions", []):
            if action not in test_source:
                failures.append(f"{scenario}: test {spec['file']} does not execution-reference {action}")
    for extra_file, fn in spec.get("also", []):
        extra_path = root / "crates" / "actions" / "tests" / extra_file
        if not extra_path.is_file():
            failures.append(f"{scenario}: required test file crates/actions/tests/{extra_file} is missing")
        elif not re.search(r"fn\s+" + re.escape(fn) + r"\s*\(", read(extra_path)):
            failures.append(f"{scenario}: required test {extra_file}::{fn} is missing")
    declared = declared_actions(root)
    in_dump = set(actions_dump(root))
    for action in spec.get("actions", []):
        if action not in declared:
            failures.append(f"{scenario}: action {action} is not declared by a #[crate::action]")
        if action not in in_dump:
            failures.append(f"{scenario}: action {action} is absent from docs/design/data/actions.json")
    for relative, marker in spec.get("markers", []):
        path = root / relative
        if not path.is_file():
            failures.append(f"{scenario}: missing {relative}")
        elif marker not in read(path):
            failures.append(f"{scenario}: {relative} lacks required marker {marker!r}")
    fixture = spec.get("fixture")
    if fixture:
        path = root / fixture
        if not path.is_file():
            failures.append(f"{scenario}: missing renderer fixture {fixture}")
        else:
            try:
                data = json.loads(read(path))
            except json.JSONDecodeError as error:
                failures.append(f"{scenario}: {fixture} is not JSON: {error}")
                data = {}
            if data.get("commit") != "92765fbd124eb23c296052b7fad7348a75ceb0f4":
                failures.append(f"{scenario}: {fixture} commit is not the pinned renderer commit")
            if data.get("adapter") != "homepage_manifest_v1":
                failures.append(f"{scenario}: {fixture} adapter is not homepage_manifest_v1")
            source = root / "crates" / "actions" / "src" / "content" / "website_adapter.rs"
            if source.is_file() and "92765fbd124eb23c296052b7fad7348a75ceb0f4" not in read(source):
                failures.append(f"{scenario}: adapter source does not pin the fixture commit")
    return failures


def global_failures(root: pathlib.Path) -> list[str]:
    failures: list[str] = []
    declared = declared_actions(root)
    in_dump = set(actions_dump(root))
    # Both directions: every content.* action declared in source is in the registry mirror and
    # every content.* action in the mirror is declared in source.
    for name in sorted(set(declared) - in_dump):
        failures.append(f"global: {name} is declared in source but absent from actions.json")
    for name in sorted(in_dump - set(declared)):
        failures.append(f"global: {name} is in actions.json but declared nowhere in crates/actions/src")
    # Scenario bindings both directions: every verify tag for a contentwp4 id is a known scenario
    # in its scenario's expected file, and every known scenario has its tag.
    tests_dir = root / "crates" / "actions" / "tests"
    for path in sorted(tests_dir.glob("content_*.rs")):
        text = read(path)
        for match in re.finditer(r"@verify=(contentwp4\.[0-9]+)\b", text):
            scenario = match.group(1)
            if scenario not in SCENARIOS:
                failures.append(f"global: unknown verify id {scenario} in {path.name}")
            elif path.name != SCENARIOS[scenario]["file"]:
                failures.append(
                    f"global: {scenario} is tagged in {path.name}, expected {SCENARIOS[scenario]['file']}"
                )
    # No video-rendering action is exposed by the video-input channel.
    for name in sorted(in_dump | set(declared)):
        if name.startswith("content.") and "video" in name and name != "content.video_input_pack":
            failures.append(f"global: unexpected video action {name} exposes rendering/duplication")
    for source in sorted((root / "crates" / "actions" / "tests").glob("content_*.rs")):
        if re.search(r'name\s*=\s*"content\.video_render"', read(source)):
            failures.append(f"global: {source.name} declares a video render action")
    return failures


def run_on_tree(root: pathlib.Path, selected: str) -> tuple[list[str], list[str]]:
    failures = global_failures(root)
    ok: list[str] = []
    for scenario in ORDER:
        if selected and scenario != selected:
            continue
        scenario_failures = check_scenario(root, scenario)
        if scenario_failures:
            failures.extend(scenario_failures)
        else:
            ok.append(scenario)
    return ok, failures


def copy_fixture_tree(source: pathlib.Path, target: pathlib.Path) -> None:
    for relative in [
        "crates/actions/src/content",
        "crates/actions/src/site",
        "crates/actions/tests/fixtures/content",
        "docs/design/data/actions.json",
    ]:
        src = source / relative
        dst = target / relative
        if src.is_dir():
            shutil.copytree(src, dst)
        else:
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)
    for name in [
        "content_website_adapter.rs",
        "content_delivery.rs",
        "content_public_links.rs",
        "content_newsletter.rs",
        "content_video_inputs.rs",
        "w1.rs",
    ]:
        dst = target / "crates" / "actions" / "tests" / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / "crates" / "actions" / "tests" / name, dst)


def negative_fixtures(source: pathlib.Path) -> list[str]:
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "base"
        copy_fixture_tree(source, base)

        cases = []

        def mutate_tree(label: str, relative: str, transform, expected: str, scenario: str) -> None:
            target = pathlib.Path(tmp) / label
            if target.exists():
                shutil.rmtree(target)
            shutil.copytree(base, target)
            path = target / relative
            if not path.exists():
                failures.append(f"fixture {label}: missing {relative}")
                return
            path.write_text(transform(read(path)), encoding="utf-8")
            cases.append((label, target, expected, scenario))

        mutate_tree(
            "action-removed-dump",
            "docs/design/data/actions.json",
            lambda text: json.dumps(
                {
                    "version": 1,
                    "actions": [a for a in json.loads(text)["actions"] if a != "content.page_render"],
                },
                indent=2,
            ) + "\n",
            "content.page_render",
            "contentwp4.1",
        )
        mutate_tree(
            "action-removed-source",
            "crates/actions/src/content/website_adapter.rs",
            lambda text: text.replace('name = "content.page_render"', 'name = "content.page_render_removed"'),
            "content.page_render",
            "contentwp4.1",
        )
        mutate_tree(
            "test-fn-removed",
            "crates/actions/tests/content_delivery.rs",
            lambda text: text.replace("fn commit_adopts_plan_bounded_retry(", "fn removed_commit_adopts("),
            "commit_adopts_plan_bounded_retry",
            "contentwp4.4",
        )
        mutate_tree(
            "verify-tag-removed",
            "crates/actions/tests/content_newsletter.rs",
            lambda text: text.replace("@verify=" + "contentwp4.8", "verify=removed"),
            "contentwp4.8",
            "contentwp4.8",
        )
        mutate_tree(
            "unknown-verify-tag",
            "crates/actions/tests/content_video_inputs.rs",
            lambda text: text.replace(
                "// @verify=" + "contentwp4.10",
                "// @verify=" + "contentwp4.10\n// @verify=" + "contentwp4.99",
            ),
            "contentwp4.99",
            "contentwp4.10",
        )
        mutate_tree(
            "dump-extra-action",
            "docs/design/data/actions.json",
            lambda text: json.dumps(
                {
                    "version": 1,
                    "actions": sorted(set(json.loads(text)["actions"]) | {"content.ghost_action"}),
                },
                indent=2,
            ) + "\n",
            "content.ghost_action",
            "contentwp4.1",
        )
        mutate_tree(
            "fixture-commit-changed",
            "crates/actions/tests/fixtures/content/renderer_contract.json",
            lambda text: json.dumps({**json.loads(text), "commit": "0" * 40}, indent=2) + "\n",
            "pinned renderer commit",
            "contentwp4.3",
        )
        mutate_tree(
            "test-file-removed",
            "crates/actions/tests/content_public_links.rs",
            lambda text: "",
            "missing test file",
            "contentwp4.7",
        )
        # A removed test file needs the file itself gone, not empty.
        removed = pathlib.Path(tmp) / "test-file-removed" / "crates" / "actions" / "tests" / "content_public_links.rs"
        if removed.exists():
            removed.unlink()

        for label, target, expected, scenario in cases:
            ok, issues = run_on_tree(target, "")
            joined = "\n".join(issues)
            if not issues:
                failures.append(f"fixture {label}: mutated tree was accepted (expected failure naming {expected!r})")
            elif expected not in joined:
                failures.append(f"fixture {label}: refusal did not name {expected!r}: {issues[:3]}")
    return failures


def main() -> int:
    ok, failures = run_on_tree(root, only)
    fixture_failures = negative_fixtures(root) if not only else []
    failures.extend(fixture_failures)
    for scenario in ok:
        print(f"ok: {scenario}")
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    if not only:
        print(f"content_wp4: all {len(ok)} scenarios passed; 8 negative fixtures refused")
    return 0


raise SystemExit(main())
PY
