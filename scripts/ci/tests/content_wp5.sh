#!/usr/bin/env bash
# content_wp5.sh — CONTENT WP5 (conveyor#2945) orchestration, workbench and vertical-slice truth.
#
# Scenario contentwp5.1  the versioned prompt/checklist pack installs the fresh-agent roles
# Scenario contentwp5.2  the content_publication card type and content.publication workflow are seeded
# Scenario contentwp5.3  the content.publication workflow runs a fixture brief with bounded loops
# Scenario contentwp5.4  workbench read actions return content status from documents and delivery state
# Scenario contentwp5.5  the content workbench screen renders status from actions only
# Scenario contentwp5.6  the M1 deterministic vertical slice runs end to end without an LLM workflow
# Scenario contentwp5.7  the M2 orchestration slice proves the workflow, newsletter refusal and video hand-off
#
# The scenario ids bind to the single test file that carries each tag; the Playwright scenario
# contentwp5.5 binds to apps/web/e2e/content-workbench.spec.ts. This harness cross-checks the seed
# assets, actions, screen and tests in both directions and does not duplicate tag declarations.
#
# Usage: bash scripts/ci/tests/content_wp5.sh [contentwp5.1 … contentwp5.7]
#        (no argument checks every scenario)
#
# Offline only: no network, no gh, no compile, no database, no browser. The Rust integration tests
# and the Playwright spec run in CI; this harness binds each scenario id to its named test and
# checks the committed seed, action declarations and web source in both directions, including
# mutated fixture copies proving that a removed role, id, loop bound, action, gate or test fails.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|contentwp5.1|contentwp5.2|contentwp5.3|contentwp5.4|contentwp5.5|contentwp5.6|contentwp5.7) ;;
  *) echo "content_wp5: unknown scenario: $only" >&2; exit 2 ;;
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

PROMPT_DIR = "seed/prompts/content-production"
ROLE_KEYS = [
    "content_researcher",
    "grounding_auditor",
    "copy_editor",
    "visual_designer",
    "benchmark_records",
    "writer",
    "visual_qa",
    "verifier",
]

SCENARIOS = {
    "contentwp5.1": {
        "file": "content_roles.rs",
        "test": "prompt_pack_and_fresh_roles",
        "markers": [
            (f"{PROMPT_DIR}/manifest.json", '"schema": "content.prompt_pack/1"'),
            (f"{PROMPT_DIR}/manifest.json", '"checklist_version": "content.checklist/1"'),
            (f"{PROMPT_DIR}/manifest.json", '"deterministic_failures_block": true'),
            (f"{PROMPT_DIR}/manifest.json", '"model_prose_never_overrides_deterministic_findings": true'),
            (f"{PROMPT_DIR}/manifest.json", '"scope": "failing_parts_only"'),
            (f"{PROMPT_DIR}/manifest.json", '"max_attempts": 3'),
            (f"{PROMPT_DIR}/manifest.json", '"finding_text"'),
            (f"{PROMPT_DIR}/manifest.json", '"screenshot_region"'),
            (f"{PROMPT_DIR}/checklist.json", '"checklist_version": "content.checklist/1"'),
            (f"{PROMPT_DIR}/checklist.json", '"deterministic": true'),
            ("seed/role-agents.json", '"key": "content_researcher"'),
            ("seed/role-agents.json", '"key": "grounding_auditor"'),
            ("seed/role-agents.json", '"key": "copy_editor"'),
            ("seed/role-agents.json", '"key": "visual_designer"'),
            ("seed/role-agents.json", '"key": "benchmark_records"'),
            ("seed/role-agents.json", '"key": "writer"'),
            ("seed/role-agents.json", '"key": "visual_qa"'),
            ("seed/role-agents.json", '"key": "verifier"'),
            ("seed/role-agents.json", '"prompt_ref": "writer@1"'),
            ("seed/role-agents.json", '"prompt_ref": "verifier@1"'),
        ],
        "test_markers": [
            "CHECKLIST_VERSION",
            "deterministic_failures_block",
            "model_prose_never_overrides_deterministic_findings",
            "failing_parts_only",
            "screenshot_region",
            "builder_certifier_distinct",
            "prompt_recipes.create",
            "prompt_recipes.activate",
            "content.copy_check",
        ],
    },
    "contentwp5.2": {
        "file": "content_workflow.rs",
        "test": "card_type_and_workflow_seeded",
        "markers": [
            ("seed/catalogue.json", '"code": "content_publication"'),
            ("seed/catalogue.json", '"label": "Content publication"'),
            ("seed/processes/types/content_publication.yaml", "card_type: content_publication"),
            ("seed/processes/types/content_publication.yaml", "key: content_publication.ready"),
            ("seed/processes/types/content_publication.yaml", "key: content_publication.doing"),
            ("seed/processes/types/content_publication.yaml", "key: content_publication.qa"),
            ("seed/processes/types/content_publication.yaml", "key: content_publication.done"),
            ("seed/processes/types/content_publication.yaml", "key: content_publication\n"),
            ("seed/processes/types/content_publication.yaml", "allowed_actions: [documents.compose, documents.get, documents.list, cards.get, cards.comment, content.page_list, content.page_get]"),
            ("seed/processes/types/content_publication.yaml", "gate_kind: human_approval"),
            ("seed/processes/workflows/catalogue.yaml", "key: content.publication"),
            ("seed/processes/workflows/catalogue.yaml", "foreach fan-out"),
            ("seed/processes/workflows/catalogue.yaml", "loopMaximum 3"),
            ("seed/processes/workflows/catalogue.yaml", "          max_iterations: 3"),
            ("seed/processes/workflows/catalogue.yaml", "kind: loop"),
            ("seed/processes/workflows/catalogue.yaml", "kind: condition"),
            ("seed/processes/workflows/catalogue.yaml", "kind: gate"),
            ("seed/processes/workflows/catalogue.yaml", "gate_kind: human_approval"),
            ("seed/processes/manifest.yaml", "content_publication.READY"),
            ("seed/processes/manifest.yaml", "content_publication.DOING"),
            ("seed/processes/manifest.yaml", "content_publication.QA"),
            ("seed/processes/manifest.yaml", "content_publication.DONE"),
        ],
        "test_markers": [
            "validate_publish",
            "PublishFacts",
            "content_publication",
            "content.publication",
            "loopMaximum",
            "human_approval",
        ],
    },
    "contentwp5.3": {
        "file": "content_workflow.rs",
        "test": "bounded_loop_deterministic_block",
        "markers": [
            ("seed/processes/workflows/catalogue.yaml", "failing_parts"),
            ("seed/processes/workflows/catalogue.yaml", "Quote the finding text or the screenshot region"),
            ("seed/processes/workflows/catalogue.yaml", "never overridden by model prose"),
            ("seed/processes/workflows/catalogue.yaml", "          max_iterations: 3"),
            ("seed/processes/workflows/catalogue.yaml", "bounded rewrite loop"),
        ],
        "test_markers": [
            "contentwp5.3",
            "LoopOverIteration",
            "model_prose",
            "rewrite",
            "re_render",
            "re_check",
            "critique",
            "blocked",
            "gate_decided",
            "fresh content editor",
        ],
    },
    "contentwp5.4": {
        "file": "content_workbench.rs",
        "test": "page_list_and_get_actions",
        "actions": ["content.page_list", "content.page_get"],
        "markers": [
            ("crates/actions/src/content/workbench.rs", 'name = "content.page_list"'),
            ("crates/actions/src/content/workbench.rs", 'name = "content.page_get"'),
            ("crates/actions/src/content/workbench.rs", "meta ? 'page_spec'"),
            ("crates/actions/src/content/workbench.rs", "tenant_id = $1"),
            ("crates/actions/src/content/workbench.rs", "content_delivery"),
            ("crates/actions/src/content/workbench.rs", "qa_report"),
            ("crates/actions/src/content/workbench.rs", "check_findings"),
            ("crates/actions/src/content/workbench.rs", "qa_artifacts"),
            ("crates/actions/src/content/workbench.rs", "pr_link"),
            ("crates/actions/src/content/workbench.rs", "resource_not_found"),
        ],
        "test_markers": [
            "contentwp5.4",
            "content.page_list",
            "content.page_get",
            "another tenant",
            "status, 404",
            "checklist_version",
        ],
    },
    "contentwp5.5": {
        "web": True,
        "file": "apps/web/e2e/content-workbench.spec.ts",
        "test": "renders_status_from_actions",
        "markers": [
            ("apps/web/src/screens/content.rs", 'const PAGE_LIST_ACTION: &str = "content.page_list"'),
            ("apps/web/src/screens/content.rs", 'const PAGE_GET_ACTION: &str = "content.page_get"'),
            ("apps/web/src/screens/content.rs", "ctx.has_action(PAGE_LIST_ACTION)"),
            ("apps/web/src/screens/content.rs", "ctx.has_action(PAGE_GET_ACTION)"),
            ("apps/web/src/screens/content.rs", "read_all_rows"),
            ("apps/web/src/screens/content.rs", ".invoke("),
            ("apps/web/src/screens/content.rs", "load_page_detail"),
            ("apps/web/src/app.rs", 'path!("/content")'),
            ("apps/web/src/app.rs", "ContentWorkbenchScreen"),
            ("apps/web/e2e/content-workbench.spec.ts", "@verify=contentwp5.5"),
            ("apps/web/e2e/content-workbench.spec.ts", 'page.goto("/content")'),
            ("apps/web/e2e/content-workbench.spec.ts", "content.page_list"),
            ("apps/web/e2e/content-workbench.spec.ts", "content.page_get"),
            ("apps/web/e2e/content-workbench.spec.ts", "/api/actions"),
        ],
        "test_markers": [],
    },
    "contentwp5.6": {
        "file": "content_e2e.rs",
        "test": "deterministic_vertical_slice",
        "actions": [
            "content.evidence_ingest",
            "content.render_chart",
            "content.figure_check",
            "content.page_render",
            "content.page_commit",
            "content.page_open_pr",
            "content.page_merge",
        ],
        "markers": [
            ("crates/actions/src/content/delivery.rs", "build_outputs_digest"),
            ("crates/actions/src/content/website_adapter.rs", "homepage_manifest_v1"),
        ],
        "test_markers": [
            "contentwp5.6",
            "homepage_manifest_v1",
            "build_verify_report",
            "build_outputs_sha256",
            "figure.stale",
            "checks_not_ok",
            "qa_report_not_passing",
            "content.page_merge",
            "npm run build",
            "content.slice_record/1",
            "merged",
        ],
    },
    "contentwp5.7": {
        "file": "content_e2e.rs",
        "test": "orchestration_slice_proof",
        "actions": [
            "content.evidence_revise",
            "content.newsletter_preview",
            "content.newsletter_send",
            "content.video_input_pack",
            "content.page_list",
            "content.page_get",
        ],
        "markers": [
            ("seed/processes/workflows/catalogue.yaml", "key: content.publication"),
            ("crates/actions/src/content/newsletter.rs", "newsletter_send_target"),
            ("crates/actions/src/content/video_inputs.rs", "studio.timeline_"),
        ],
        "test_markers": [
            "contentwp5.7",
            "superseded_claim_ids",
            "newsletter_not_approved",
            "self_approved",
            "timeline_handoff",
            "adopted_issues",
            "content.slice_record/1",
            'json!(["M1", "M2"])',
            "merged",
        ],
    },
}
ORDER = [f"contentwp5.{n}" for n in range(1, 8)]


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def declared_actions(root: pathlib.Path) -> dict[str, list[str]]:
    """content.* action name -> source paths that declare it with #[crate::action(...)]."""
    found: dict[str, list[str]] = {}
    base = root / "crates" / "actions" / "src"
    for path in sorted(base.rglob("*.rs")):
        text = read(path)
        for match in re.finditer(r'name\s*=\s*"(content\.[a-z0-9_]+)"', text):
            found.setdefault(match.group(1), []).append(str(path.relative_to(root)))
    return found


def check_prompt_pack(root: pathlib.Path, failures: list[str]) -> None:
    pack = root / PROMPT_DIR
    if not pack.is_dir():
        failures.append(f"contentwp5.1: missing prompt pack directory {PROMPT_DIR}")
        return
    manifest_path = pack / "manifest.json"
    checklist_path = pack / "checklist.json"
    for path in (manifest_path, checklist_path):
        if not path.is_file():
            failures.append(f"contentwp5.1: missing {path.relative_to(root)}")
            return
    try:
        manifest = json.loads(read(manifest_path))
    except json.JSONDecodeError as error:
        failures.append(f"contentwp5.1: manifest.json is not JSON: {error}")
        return
    try:
        checklist = json.loads(read(checklist_path))
    except json.JSONDecodeError as error:
        failures.append(f"contentwp5.1: checklist.json is not JSON: {error}")
        return
    if manifest.get("checklist_version") != checklist.get("checklist_version"):
        failures.append("contentwp5.1: manifest and checklist carry different checklist_version")
    roles = manifest.get("roles") or []
    keys = [role.get("key") for role in roles]
    if sorted(keys) != sorted(ROLE_KEYS):
        failures.append(f"contentwp5.1: manifest roles are {keys}, expected {ROLE_KEYS}")
    for role in roles:
        key = role.get("key", "?")
        for field in ("purpose", "input_schema", "output_schema"):
            if not str(role.get(field, "")).strip():
                failures.append(f"contentwp5.1: role {key} lacks {field}")
        allowed = role.get("allowed_actions") or []
        if not allowed:
            failures.append(f"contentwp5.1: role {key} has no allowed_actions")
        if not role.get("refusal_rules"):
            failures.append(f"contentwp5.1: role {key} has no refusal_rules")
        prompt_file = role.get("prompt_file", "")
        prompt_path = pack / prompt_file
        if not prompt_file or not prompt_path.is_file():
            failures.append(f"contentwp5.1: role {key} prompt file is missing: {prompt_file}")
            continue
        prompt = read(prompt_path).lower()
        if "deterministic" not in prompt:
            failures.append(f"contentwp5.1: role {key} prompt does not state the deterministic gate")
        if not any(
            phrase in prompt
            for phrase in ("never override", "never overridden", "always blocks", "never overrides")
        ):
            failures.append(f"contentwp5.1: role {key} prompt lacks the prose-override refusal")
    # Critique roles quote their finding text or screenshot region and bound the rewrite loop.
    for key in ("copy_editor", "writer", "visual_qa", "verifier"):
        role = next((role for role in roles if role.get("key") == key), None)
        if role is None:
            continue
        prompt_path = pack / role.get("prompt_file", "")
        if prompt_path.is_file():
            prompt = read(prompt_path).lower()
            if "quote" not in prompt or not ("screenshot" in prompt or "finding text" in prompt):
                failures.append(f"contentwp5.1: role {key} prompt lacks the quoted critique rule")


def check_web_scenario(root: pathlib.Path, scenario: str, spec: dict, failures: list[str]) -> None:
    screen_path = root / "apps" / "web" / "src" / "screens" / "content.rs"
    spec_path = root / "apps" / "web" / "e2e" / "content-workbench.spec.ts"
    if not screen_path.is_file():
        failures.append(f"{scenario}: missing screen apps/web/src/screens/content.rs")
        return
    screen = read(screen_path)
    # No hand-written API route and no fixture data in the screen.
    if '"/api/' in screen:
        failures.append(f"{scenario}: screen names a hand-written API route")
    if "fetch(" in screen:
        failures.append(f"{scenario}: screen calls fetch directly instead of the action client")
    if "data-fixture=" in screen or re.search(r"\b(?:const|static)\s+[A-Za-z0-9_]*FIXTURE\b", screen):
        failures.append(f"{scenario}: screen renders a static fixture")
    if not spec_path.is_file():
        failures.append(f"{scenario}: missing spec apps/web/e2e/content-workbench.spec.ts")
        return
    spec_text = read(spec_path)
    if not re.search(r"test\(\s*[\"'][^\"']*" + re.escape(spec["test"]) + r"[^\"']*[\"']", spec_text):
        failures.append(f"{scenario}: Playwright test {spec['test']} is missing")
    if spec_text.count("@verify=" + scenario) < 1:
        failures.append(f"{scenario}: spec carries no @verify={scenario} tag")
    if 'page.goto("/content")' not in spec_text:
        failures.append(f"{scenario}: spec never visits the /content route")
    for action in ("content.page_list", "content.page_get"):
        if action not in spec_text:
            failures.append(f"{scenario}: spec never references {action}")
    if "/api/actions" not in spec_text:
        failures.append(f"{scenario}: spec never proves the GET /api/actions manifest gate")


def check_scenario(root: pathlib.Path, scenario: str) -> list[str]:
    failures: list[str] = []
    spec = SCENARIOS[scenario]
    if spec.get("web"):
        check_web_scenario(root, scenario, spec, failures)
    else:
        test_path = root / "crates" / "actions" / "tests" / spec["file"]
        if not test_path.is_file():
            failures.append(f"{scenario}: missing test file crates/actions/tests/{spec['file']}")
        else:
            test_source = read(test_path)
            test_fn = spec["test"]
            if not re.search(r"fn\s+" + re.escape(test_fn) + r"\s*\(", test_source):
                failures.append(f"{scenario}: test fn {spec['file']}::{test_fn} is missing")
            else:
                before = test_source[: test_source.find(f"fn {test_fn}")]
                window = before[-3000:]
                if not re.search(r"#\[(?:tokio::)?test[^\]]*\]", window):
                    failures.append(
                        f"{scenario}: {spec['file']}::{test_fn} is not a #[test]/#[tokio::test]"
                    )
            if not re.search(r"@verify=" + re.escape(scenario) + r"\b", test_source):
                failures.append(f"{scenario}: {spec['file']} carries no @verify={scenario} tag")
            for marker in spec.get("test_markers", []):
                if marker not in test_source:
                    failures.append(f"{scenario}: {spec['file']} lacks assertion marker {marker!r}")
            declared = declared_actions(root)
            for action in spec.get("actions", []):
                if action not in declared:
                    failures.append(
                        f"{scenario}: action {action} is not declared by a #[crate::action]"
                    )
                if action not in test_source:
                    failures.append(
                        f"{scenario}: test {spec['file']} does not execution-reference {action}"
                    )
    for relative, marker in spec.get("markers", []):
        path = root / relative
        if not path.is_file():
            failures.append(f"{scenario}: missing {relative}")
        elif marker not in read(path):
            failures.append(f"{scenario}: {relative} lacks required marker {marker!r}")
    if scenario == "contentwp5.1":
        check_prompt_pack(root, failures)
    for action in spec.get("actions", []):
        if action not in declared_actions(root):
            failures.append(f"{scenario}: action {action} is not declared by a #[crate::action]")
    return failures


def global_failures(root: pathlib.Path) -> list[str]:
    failures: list[str] = []
    # Scenario bindings both directions for the Rust tests: every verify tag for contentwp5.* in a
    # content_*.rs test file names a known scenario and its expected file, and no tag is outside.
    tests_dir = root / "crates" / "actions" / "tests"
    for path in sorted(tests_dir.glob("content_*.rs")):
        text = read(path)
        for match in re.finditer(r"@verify=(contentwp5\.[0-9]+)\b", text):
            scenario = match.group(1)
            if scenario not in SCENARIOS:
                failures.append(f"global: unknown verify id {scenario} in {path.name}")
                continue
            expected = SCENARIOS[scenario]["file"]
            if expected.startswith("apps/"):
                failures.append(
                    f"global: {scenario} is tagged in {path.name}, expected {expected}"
                )
            elif path.name != expected:
                failures.append(
                    f"global: {scenario} is tagged in {path.name}, expected {expected}"
                )
    # The eight fresh roles are installed through role-agents.json and the prompt pack's recipes.
    role_agents_path = root / "seed" / "role-agents.json"
    if role_agents_path.is_file():
        try:
            role_agents = json.loads(read(role_agents_path))
        except json.JSONDecodeError as error:
            failures.append(f"global: seed/role-agents.json is not JSON: {error}")
            role_agents = {}
        role_text = role_agents.get("role_text", {})
        agents = {agent.get("key"): agent for agent in role_agents.get("agents", [])}
        for key in ROLE_KEYS:
            if key not in role_text or not str(role_text[key]).strip():
                failures.append(f"global: role_text for {key} is missing or empty")
            if key not in agents:
                failures.append(f"global: agents[] does not declare {key}")
            elif agents[key].get("prompt_ref") != f"{key}@1":
                failures.append(
                    f"global: {key} prompt_ref is {agents[key].get('prompt_ref')!r}, expected {key}@1"
                )
    # The content_publication type and workflow are unique and the manifest lists all four.
    catalogue_path = root / "seed" / "catalogue.json"
    if catalogue_path.is_file():
        try:
            catalogue = json.loads(read(catalogue_path))
        except json.JSONDecodeError as error:
            failures.append(f"global: seed/catalogue.json is not JSON: {error}")
            catalogue = {}
        matches = [
            card
            for card in catalogue.get("card_types", [])
            if card.get("code") == "content_publication"
        ]
        if len(matches) != 1:
            failures.append(
                f"global: seed/catalogue.json carries {len(matches)} content_publication card types, expected 1"
            )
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
        "seed/prompts/content-production",
        "crates/actions/src/content",
        "apps/web/src/screens",
        "apps/web/e2e",
    ]:
        src = source / relative
        dst = target / relative
        if src.is_dir():
            shutil.copytree(src, dst)
    for relative in [
        "seed/role-agents.json",
        "seed/catalogue.json",
        "seed/processes/types/content_publication.yaml",
        "seed/processes/workflows/catalogue.yaml",
        "seed/processes/manifest.yaml",
        "apps/web/src/app.rs",
    ]:
        dst = target / relative
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / relative, dst)
    for name in [
        "content_roles.rs",
        "content_workflow.rs",
        "content_workbench.rs",
        "content_e2e.rs",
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
            "role-removed",
            "seed/role-agents.json",
            lambda text: text.replace('"key": "grounding_auditor"', '"key": "grounding_auditor_removed"'),
            "grounding_auditor",
            "contentwp5.1",
        )
        mutate_tree(
            "card-type-removed",
            "seed/catalogue.json",
            lambda text: text.replace('"code": "content_publication"', '"code": "content_publication_removed"'),
            "content_publication",
            "contentwp5.2",
        )
        mutate_tree(
            "workflow-loop-bound-changed",
            "seed/processes/workflows/catalogue.yaml",
            lambda text: text.replace("          max_iterations: 3", "          max_iterations: 5", 1),
            "max_iterations: 3",
            "contentwp5.2",
        )
        mutate_tree(
            "manifest-entry-removed",
            "seed/processes/manifest.yaml",
            lambda text: text.replace(
                "  - {key: content_publication.READY, file: types/content_publication.yaml, list: ready}\n",
                "",
            ),
            "content_publication.READY",
            "contentwp5.2",
        )
        mutate_tree(
            "workflow-test-renamed",
            "crates/actions/tests/content_workflow.rs",
            lambda text: text.replace(
                "fn bounded_loop_deterministic_block(",
                "fn removed_bounded_loop(",
            ),
            "bounded_loop_deterministic_block",
            "contentwp5.3",
        )
        mutate_tree(
            "action-removed-source",
            "crates/actions/src/content/workbench.rs",
            lambda text: text.replace(
                'name = "content.page_list"',
                'name = "content.page_list_removed"',
            ),
            "content.page_list",
            "contentwp5.4",
        )
        mutate_tree(
            "web-gating-removed",
            "apps/web/src/screens/content.rs",
            lambda text: text.replace("ctx.has_action(PAGE_LIST_ACTION)", "true"),
            "has_action(PAGE_LIST_ACTION)",
            "contentwp5.5",
        )
        mutate_tree(
            "web-spec-tag-removed",
            "apps/web/e2e/content-workbench.spec.ts",
            lambda text: text.replace("@verify=contentwp5.5", "@verify=removed"),
            "contentwp5.5",
            "contentwp5.5",
        )
        mutate_tree(
            "web-hand-written-route",
            "apps/web/src/screens/content.rs",
            lambda text: text.replace(
                'const PAGE_LIST_ACTION: &str = "content.page_list";',
                'const PAGE_LIST_ACTION: &str = "/api/content/pages";',
            ),
            "hand-written API route",
            "contentwp5.5",
        )
        mutate_tree(
            "verify-tag-removed",
            "crates/actions/tests/content_e2e.rs",
            lambda text: text.replace("@verify=contentwp5.6", "verify=removed"),
            "contentwp5.6",
            "contentwp5.6",
        )
        mutate_tree(
            "unknown-verify-tag",
            "crates/actions/tests/content_e2e.rs",
            lambda text: text.replace(
                "// @verify=contentwp5.7",
                "// @verify=contentwp5.7\n// @verify=contentwp5.99",
            ),
            "contentwp5.99",
            "contentwp5.7",
        )
        mutate_tree(
            "test-file-removed",
            "crates/actions/tests/content_workbench.rs",
            lambda text: "",
            "missing test file",
            "contentwp5.4",
        )
        removed = (
            pathlib.Path(tmp)
            / "test-file-removed"
            / "crates"
            / "actions"
            / "tests"
            / "content_workbench.rs"
        )
        if removed.exists():
            removed.unlink()

        for label, target, expected, scenario in cases:
            ok, issues = run_on_tree(target, "")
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
        print(f"content_wp5: all {len(ok)} scenarios passed; 12 negative fixtures refused")
    return 0


raise SystemExit(main())
PY
