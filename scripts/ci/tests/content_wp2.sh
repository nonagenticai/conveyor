#!/usr/bin/env bash
# content_wp2.sh — CONTENT WP2 (conveyor#2943) figures, deterministic checks and shared assets.
#
# @verify=contentwp2.1  Mermaid renders static SVG and HTML renders support 2x, full-page and clip
# @verify=contentwp2.2  a chart renders from ledger data and records its figure plan
# @verify=contentwp2.3  figure check refuses stale, incomplete, unsafe or mislabelled figures
# @verify=contentwp2.4  deterministic checks fail unsafe copy, stale evidence and broken SEO/i18n
# @verify=contentwp2.5  clean content passes with the pinned checklist version and scoped exemptions
# @verify=contentwp2.6  stills, audio and decks share the figure/asset plan and checks
# @verify=contentwp2.7  blog actions, five tables, workflows and publish pattern stay unchanged
# @verify=contentwp2.8  blog review convergence and certification stay unchanged, no content fork
#
# Usage: bash scripts/ci/tests/content_wp2.sh [contentwp2.1 … contentwp2.8]
#        (no argument checks every scenario)
#
# Offline only: no network, no gh, no compile, no database. The Rust integration tests run in
# the PR's checks shard; this harness binds each scenario id to its named test target and checks
# the action declarations, registries, migration, workflows and Dockerfile in both directions,
# including mutated fixture copies proving that a removed id, test, action, table or pin fails.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|contentwp2.1|contentwp2.2|contentwp2.3|contentwp2.4|contentwp2.5|contentwp2.6|contentwp2.7|contentwp2.8) ;;
  *) echo "content_wp2: unknown scenario: $only" >&2; exit 2 ;;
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

SCENARIOS = {
    "contentwp2.1": {
        "file": "media_content_render.rs",
        "test": "mermaid_and_html_render_extensions",
        "actions": ["media.render_mermaid", "media.render_html"],
        "markers": [
            ("crates/actions/src/media.rs", "media.render_mermaid"),
            ("crates/actions/src/media.rs", "MERMAID_CLI_VERSION"),
            ("crates/actions/src/media.rs", "device_scale_factor"),
            ("crates/actions/src/media.rs", "full_page"),
            ("crates/actions/src/media.rs", "omit_background"),
            ("crates/actions/src/media.rs", "validate_render_budget"),
            ("crates/actions/src/media.rs", "egress_not_permitted"),
            ("apps/media/src/browser/mermaid.rs", "validate_static_svg"),
            ("apps/media/src/browser/mermaid.rs", "RENDERER_VERSION"),
            ("apps/media/src/svg_safety.rs", "svg_external_reference"),
            ("apps/media/src/browser/render.rs", "pixel_cap_exceeded"),
            ("apps/media/src/browser/render.rs", "byte_cap_exceeded"),
            ("apps/media/contract/parity.toml", "media.render_mermaid"),
            ("docker/Dockerfile.service", "@mermaid-js/mermaid-cli@"),
        ],
        "test_markers": [
            "media.render_mermaid",
            "device_scale_factor",
            "full_page",
            "omit_background",
            "unbounded_clip",
            "pixel_cap_exceeded",
            "byte_cap_exceeded",
            "svg_external_reference",
            "egress_not_permitted",
        ],
    },
    "contentwp2.2": {
        "file": "content_figures.rs",
        "test": "chart_from_ledger_records_plan",
        "actions": ["content.render_chart"],
        "markers": [
            ("crates/actions/src/content/figures.rs", "content.figure_plan/1"),
            ("crates/actions/src/content/figures.rs", "source_document_id"),
            ("crates/actions/src/content/figures.rs", "source_sha256"),
            ("crates/actions/src/content/figures.rs", "render_document_id"),
            ("crates/actions/src/content/figures.rs", "render_sha256"),
            ("crates/actions/src/content/figures.rs", "data_refs"),
            ("crates/actions/src/content/figures.rs", "ledger_field_missing"),
            ("crates/actions/src/content/figures.rs", "chart_data"),
            ("crates/render/src/chart.rs", "render_chart"),
        ],
        "test_markers": [
            "content.render_chart",
            "content.figure_plan/1",
            "source_document_id",
            "source_sha256",
            "render_document_id",
            "render_sha256",
            "data_refs",
            "ledger_field_missing",
            "grouped_bar",
            "scorecard",
        ],
    },
    "contentwp2.3": {
        "file": "content_figures.rs",
        "test": "provenance_freshness_svg_safety",
        "actions": ["content.figure_check"],
        "markers": [
            ("crates/actions/src/content/figures.rs", "stale_figure"),
            ("crates/actions/src/content/figures.rs", "unsafe_svg"),
            ("crates/actions/src/content/figures.rs", "data_dashboard"),
            ("crates/actions/src/content/figures.rs", "design_mock"),
            ("crates/actions/src/content/figures.rs", "provenance_mislabeled"),
            ("crates/actions/src/content/figures.rs", "alt_missing"),
            ("crates/actions/src/content/figures.rs", "caption_missing"),
            ("crates/actions/src/content/figures.rs", "dimensions_missing"),
            ("apps/media/src/svg_safety.rs", "svg_script"),
        ],
        "test_markers": [
            "content.figure_check",
            "figure.stale",
            "stale_figure",
            "alt_missing",
            "caption_missing",
            "dimensions_missing",
            "unsafe_svg",
            "svg_script",
            "svg_external_reference",
            "provenance_mislabeled",
            "data_dashboard",
            "design_mock",
        ],
    },
    "contentwp2.4": {
        "file": "content_checks.rs",
        "test": "copy_evidence_seo_link",
        "actions": ["content.copy_check", "content.evidence_check", "content.seo_a11y_check"],
        "markers": [
            ("crates/actions/src/content/checks.rs", "copy.api_route"),
            ("crates/actions/src/content/checks.rs", "copy.port_literal"),
            ("crates/actions/src/content/checks.rs", "copy.commit_hash"),
            ("crates/actions/src/content/checks.rs", "copy.internal_hostname"),
            ("crates/actions/src/content/checks.rs", "copy.localhost"),
            ("crates/actions/src/content/checks.rs", "copy.tenant_id"),
            ("crates/actions/src/content/checks.rs", "copy.environment_prefix"),
            ("crates/actions/src/content/checks.rs", "copy.private_path"),
            ("crates/actions/src/content/checks.rs", "copy.design_mock_as_product"),
            ("crates/actions/src/content/checks.rs", "copy.developer_diary"),
            ("crates/actions/src/content/checks.rs", "copy.benchmark_caveat"),
            ("crates/actions/src/content/checks.rs", "claim_superseded"),
            ("crates/actions/src/content/checks.rs", "claim_retracted"),
            ("crates/actions/src/content/checks.rs", "benchmark_caveat_missing"),
            ("crates/actions/src/content/checks.rs", "mixed_ref_kinds"),
            ("crates/actions/src/content/checks.rs", "broken_internal_link"),
            ("crates/actions/src/content/checks.rs", "data_tr_markers"),
            ("crates/actions/src/content/checks.rs", "image_alt_missing"),
            ("crates/actions/src/content/checks.rs", "duplicate_block_id"),
            ("crates/actions/src/content/checks.rs", "checklist_version"),
        ],
        "test_markers": [
            "content.copy_check",
            "content.evidence_check",
            "content.seo_a11y_check",
            "copy.api_route",
            "copy.port_literal",
            "copy.commit_hash",
            "copy.internal_hostname",
            "copy.localhost",
            "copy.tenant_id",
            "copy.environment_prefix",
            "copy.private_path",
            "copy.design_mock_as_product",
            "copy.developer_diary",
            "copy.benchmark_caveat",
            "claim_superseded",
            "claim_retracted",
            "benchmark_caveat_missing",
            "mixed_ref_kinds",
            "broken_internal_link",
            "data_tr_markers",
            "image_alt_missing",
            "duplicate_block_id",
            "checklist_version",
            "warning",
        ],
    },
    "contentwp2.5": {
        "file": "content_checks.rs",
        "test": "clean_content_passes_with_checklist_version",
        "actions": [
            "content.copy_check",
            "content.evidence_check",
            "content.seo_a11y_check",
            "content.public_link_check",
        ],
        "markers": [
            ("crates/actions/src/content/checks.rs", "CHECKLIST_VERSION"),
            ("crates/actions/src/content/checks.rs", "content.checklist/1"),
            ("crates/actions/src/content/checks.rs", "ExemptionOut"),
            ("crates/actions/src/content/checks.rs", "apply_exemptions"),
            ("crates/actions/src/content/checks.rs", "checklist_version_mismatch"),
        ],
        "test_markers": [
            "CHECKLIST_VERSION",
            "exemptions",
            "applied",
            "content.public_link_check",
            "copy.private_path",
            "copy.api_route",
        ],
    },
    "contentwp2.6": {
        "file": "content_multimedia_assets.rs",
        "test": "shared_asset_plan_and_checks",
        "actions": ["content.figure_check", "content.public_link_check", "content.copy_check"],
        "markers": [
            ("crates/actions/src/content/figures.rs", "shared_asset_plan"),
            ("crates/actions/src/content/figures.rs", "asset_figure_entry"),
            ("crates/actions/src/content/figures.rs", "duration_ms"),
            ("crates/actions/src/content/figures.rs", "deck"),
            ("crates/actions/src/content/mod.rs", "figures"),
        ],
        "test_markers": [
            "produce.still",
            "media.generate_image",
            "media.generate_svg",
            "produce.speech",
            "media.captions",
            "decks.render",
            "content.figure_plan/1",
            "duration_ms",
            "provenance_mislabeled",
            "content.public_link_check",
            "#2742",
        ],
    },
    "contentwp2.7": {
        "file": "blog_publish.rs",
        "test": "one_pr_no_merge",
        "actions": [],
        "markers": [
            ("crates/actions/src/blog/mod.rs", "blog.manifest_parse"),
            ("migrations/0167_blog_evidence.sql", "CREATE TABLE blog_claim"),
            ("migrations/0167_blog_evidence.sql", "CREATE TABLE blog_artefact"),
            ("migrations/0167_blog_evidence.sql", "CREATE TABLE blog_open_question"),
            ("migrations/0167_blog_evidence.sql", "CREATE TABLE blog_article_evidence"),
            ("migrations/0167_blog_evidence.sql", "CREATE TABLE blog_review"),
            ("seed/processes/workflows/catalogue.yaml", "- key: blog.research"),
            ("seed/processes/workflows/catalogue.yaml", "- key: blog.divergent_authoring"),
            ("seed/processes/workflows/catalogue.yaml", "- key: blog.review"),
        ],
        "test_markers": ["blog.publish", "adopted", "pr_number"],
    },
    "contentwp2.8": {
        "file": "blog_review.rs",
        "test": "b06_3_failed_review_is_counted_as_rework",
        "actions": [],
        "markers": [
            ("crates/actions/src/blog/mod.rs", "blog.review_converge"),
            ("crates/actions/src/blog/mod.rs", "blog.review_certify"),
            ("crates/actions/src/blog/mod.rs", "blog.review_recheck"),
            ("seed/processes/workflows/catalogue.yaml", "- key: blog.review"),
        ],
        "test_markers": ["b06_3_failed_review_is_counted_as_rework", "rework", "blog"],
    },
}
ORDER = [f"contentwp2.{n}" for n in range(1, 9)]


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def in_scope_action(name: str) -> bool:
    return (
        name.startswith("content.")
        or name.startswith("blog.")
        or name in ("media.render_mermaid", "media.render_html")
    )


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
            if in_scope_action(name):
                found.setdefault(name, []).append(str(path.relative_to(root)))
    return found


def actions_dump(root: pathlib.Path) -> list[str]:
    document = json.loads(read(root / "docs" / "design" / "data" / "actions.json"))
    return [
        name
        for name in document.get("actions", [])
        if isinstance(name, str) and in_scope_action(name)
    ]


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
    return failures


def global_failures(root: pathlib.Path) -> list[str]:
    failures: list[str] = []
    declared = declared_actions(root)
    in_dump = set(actions_dump(root))
    # Both directions: every in-scope action declared in source is in the registry mirror and
    # every in-scope action in the mirror is declared in source.
    for name in sorted(set(declared) - in_dump):
        failures.append(f"global: {name} is declared in source but absent from actions.json")
    for name in sorted(in_dump - set(declared)):
        failures.append(f"global: {name} is in actions.json but declared nowhere in crates/actions/src")
    # Scenario bindings both directions: every @verify=contentwp2.* tag is a known scenario in
    # its expected file, and every known scenario has its tag.
    tests_dir = root / "crates" / "actions" / "tests"
    if tests_dir.is_dir():
        for path in sorted(tests_dir.glob("*.rs")):
            text = read(path)
            for match in re.finditer(r"@verify=(contentwp2\.[0-9]+)\b", text):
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
    # Blog boundary: the 38 blog.* actions are unchanged, no content.* action replaces or wraps
    # one, and no content source declares a blog.* action.
    blog_names = sorted(name for name in in_dump if name.startswith("blog."))
    if len(blog_names) != 38:
        failures.append(f"global: the blog.* action count moved from 38 to {len(blog_names)}")
    content_names = {name for name in in_dump | set(declared) if name.startswith("content.")}
    overlap = sorted(content_names & set(blog_names))
    if overlap:
        failures.append(f"global: content.* overlaps blog.* actions: {overlap}")
    content_dir = root / "crates" / "actions" / "src" / "content"
    if content_dir.is_dir():
        for path in sorted(content_dir.rglob("*.rs")):
            text = read(path)
            if re.search(r'name\s*=\s*"blog\.', text):
                failures.append(f"global: {path.name} declares a blog.* action")
            if re.search(r'"content\.[a-z0-9_]*blog', text):
                failures.append(f"global: {path.name} declares a content.*blog wrapper action")
    # #2742 keeps deck theme tokens and Office export: no content.* deck/theme/office action.
    for name in sorted(content_names):
        lower = name.lower()
        if any(needle in lower for needle in ("deck", "theme", "office", "thmx", "potx")):
            failures.append(f"global: {name} takes deck theme/Office export from #2742")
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


FIXTURE_FILES = [
    "crates/actions/src/media.rs",
    "crates/actions/src/blog_commission.rs",
    "crates/actions/src/blog_start.rs",
    "crates/actions/src/content/mod.rs",
    "crates/render/src/chart.rs",
    "apps/media/src/browser/mermaid.rs",
    "apps/media/src/svg_safety.rs",
    "apps/media/src/browser/render.rs",
    "apps/media/contract/parity.toml",
    "docker/Dockerfile.service",
    "migrations/0167_blog_evidence.sql",
    "seed/processes/workflows/catalogue.yaml",
    "docs/design/data/actions.json",
    "crates/actions/tests/media_content_render.rs",
    "crates/actions/tests/content_figures.rs",
    "crates/actions/tests/content_checks.rs",
    "crates/actions/tests/content_multimedia_assets.rs",
    "crates/actions/tests/blog_publish.rs",
    "crates/actions/tests/blog_review.rs",
]
FIXTURE_DIRS = [
    "crates/actions/src/content",
    "crates/actions/src/blog",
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
        shutil.copy2(src, dst)


def negative_fixtures(source: pathlib.Path) -> list[str]:
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "base"
        copy_fixture_tree(source, base)

        cases = []

        def mutate_tree(label: str, relative: str, transform, expected: str, scenario: str = "") -> None:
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
            "chart-action-removed-dump",
            "docs/design/data/actions.json",
            lambda text: json.dumps(
                {
                    "version": 1,
                    "actions": [a for a in json.loads(text)["actions"] if a != "content.render_chart"],
                },
                indent=2,
            ) + "\n",
            "content.render_chart",
        )
        mutate_tree(
            "copy-action-removed-source",
            "crates/actions/src/content/checks.rs",
            lambda text: text.replace('name = "content.copy_check"', 'name = "content.copy_check_removed"'),
            "content.copy_check",
        )
        mutate_tree(
            "mermaid-action-renamed",
            "crates/actions/src/media.rs",
            lambda text: text.replace('name = "media.render_mermaid"', 'name = "media.render_mermaid_removed"'),
            "media.render_mermaid",
        )
        mutate_tree(
            "test-fn-removed",
            "crates/actions/tests/content_figures.rs",
            lambda text: text.replace("fn chart_from_ledger_records_plan(", "fn removed_chart_plan("),
            "chart_from_ledger_records_plan",
        )
        mutate_tree(
            "verify-tag-removed",
            "crates/actions/tests/content_checks.rs",
            lambda text: text.replace("@verify=contentwp2.4", "@verify=removed"),
            "contentwp2.4",
        )
        mutate_tree(
            "unknown-verify-tag",
            "crates/actions/tests/content_multimedia_assets.rs",
            lambda text: text.replace(
                "@verify=contentwp2.6",
                "@verify=contentwp2.6\n// @verify=contentwp2.99",
            ),
            "contentwp2.99",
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
        )
        mutate_tree(
            "dockerfile-pin-removed",
            "docker/Dockerfile.service",
            lambda text: text.replace("@mermaid-js/mermaid-cli@", "mermaid-cli@"),
            "@mermaid-js/mermaid-cli@",
        )
        mutate_tree(
            "blog-table-removed",
            "migrations/0167_blog_evidence.sql",
            lambda text: text.replace("CREATE TABLE blog_review", "CREATE TABLE removed_blog_review"),
            "blog_review",
        )
        mutate_tree(
            "blog-workflow-removed",
            "seed/processes/workflows/catalogue.yaml",
            lambda text: text.replace("  - key: blog.review\n", "  - key: removed_blog_review\n"),
            "blog.review",
        )
        # A removed test file needs the file itself gone, not empty.
        removed_target = pathlib.Path(tmp) / "test-file-removed"
        shutil.copytree(base, removed_target)
        removed = removed_target / "crates" / "actions" / "tests" / "media_content_render.rs"
        if removed.exists():
            removed.unlink()
        cases.append(("test-file-removed", removed_target, "missing test file"))

        for label, target, expected in cases:
            _ok, issues = run_on_tree(target, "")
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
        print(f"content_wp2: all {len(ok)} scenarios passed; 11 negative fixtures refused")
    return 0


raise SystemExit(main())
PY
