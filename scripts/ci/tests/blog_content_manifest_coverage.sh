#!/usr/bin/env bash
# conveyor — the BLOG-PROGRAMME and CONTENT projects' acceptance manifest backfill (T0 delivery #4339).
#
# BLOG-PROGRAMME and CONTENT had manifests without the behavioural contract: BLOG-PROGRAMME
# carried only the BLOG-PROGRAMME-capability-gate command check; CONTENT carried 13 check rows of
# which CONTENT.4–9, 11 and 13 were file-existence (paperwork) checks; neither declared
# evidence_class behavioural, <KEY>-scope-coverage, [[scenario]] rows or a [[scope]] map.
# This fixture proves the backfilled manifests: each declares evidence_class behavioural, its
# scope-coverage check and its behavioural @verify scenarios bound to the offline proof harness;
# each scenario command runs at HEAD and prints its ok line. A scope item is mapped only to the
# scenarios that test its whole subject (SUBJECT_ROWS). Every other requirement, deliverable and
# declared output of the plan is a named open gap, so verify-project.py:check_scope_coverage must
# fail for both projects on exactly those gaps; it passes only on a fixture copy that maps them.
#
# @verify=BCMC.1 — each BLOG-PROGRAMME/CONTENT manifest declares evidence_class behavioural, its behavioural scenarios bound to the proof harness and exactly the expected checks, whole commands (with the CI evidence pin check id, filters and merge SHA), severities, pin descriptions and gate_checks, the expected proof harness row for every scenario, maps a scope item at most once and only to the scenarios that test its whole subject, names every other requirement, deliverable, declared output and live node as an open gap, records that no prior id was dropped, and every tampered copy is refused
# @verify=BCMC.2 — every BLOG-PROGRAMME/CONTENT manifest scenario command runs at HEAD, exits 0 and prints ok: <scenario-id>; the proof harness refuses an unknown filter and a named Rust test that is ignored or missing
# @verify=BCMC.3 — verify-project.py:check_scope_coverage fails for BLOG-PROGRAMME and CONTENT on exactly their unmapped requirements and deliverable on a fixture snapshot whose approved frozen scope baseline carries them, passes on a fixture copy that maps those items, and then fails naming the uncovered requirement or scenario when a scope row or a run is removed
# @verify=BCMC.4 — the REMED manifest passes the same guard as BCMC.1: exactly the expected scenarios, proof harness rows, checks, commands, severities, pin description and gate_checks, no scope row for an item a scenario tests only in part, every requirement, deliverable and live node named as an open gap, and every tampered copy refused
#
# Offline: temp snapshots and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/blog_content_manifest_coverage.sh [BCMC.1|BCMC.2|BCMC.3|BCMC.4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|BCMC.1|BCMC.2|BCMC.3|BCMC.4) ;;
  *) echo "blog_content_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40
PROOF = "scripts/ci/tests/blog_content_projects_acceptance_proof.sh"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
REMED_PROOF = "scripts/ci/tests/remed_acceptance_proof.sh"
PROOFS = {"BLOG-PROGRAMME": PROOF, "CONTENT": PROOF, "REMED": REMED_PROOF}
KEYS = ["BLOG-PROGRAMME", "CONTENT"]
EXPECTED = {
    "BLOG-PROGRAMME": [
        "BLOG-PROGRAMME.1", "BLOG-PROGRAMME.2", "BLOG-PROGRAMME.3",
        "svc-32.1", "svc-32.2", "svc-32.3", "svc-32.4",
    ],
    "CONTENT": [f"CONTENT.{n}" for n in range(1, 14)],
    "REMED": [f"REMED.{n}" for n in range(1, 12)],
}
# The scope rows allowed today: an item is listed only when a scenario tests its whole subject,
# because check_scope_coverage counts any row as covered.
# Everything else in the plan is an open gap that the manifest must name. To map another item,
# first add the scenario that fails when the item is not delivered, then list the item here.
SUBJECT_ROWS = {
    "BLOG-PROGRAMME": {},
    "CONTENT": {},
    "REMED": {},
}
# Every live WBS node of the approved scope baselines (and REMED's later tranche-0 closeout node).
LIVE_NODES = {
    "BLOG-PROGRAMME": [
        "01a2c1aa-24a6-7f44-bd3a-6405fa566899",
        "01a2c1aa-3a3e-7f2e-8016-1328f67b2448",
        "01a2c1aa-5038-7adf-ab9a-1258d6376542",
        "01a2c1aa-66ea-7af2-9ce5-99f09b4ff966",
        "01a2c1aa-7c39-7a8c-b136-03421e345ca4",
        "01a27f48-3792-70b7-8c98-6ec35955ff0b",
        "01a27f48-7cf9-7cf5-8532-f964b35ee831",
        "01a24d28-ff82-7395-84dc-77a7c3ecb91b",
        "01a24d28-ffb5-7f41-b558-931cb3615267",
        "01a24d28-ffe9-7284-9e8f-a36dd2a11782",
        "01a24d29-001f-798b-a559-237b13ff5a88",
        "01a24d29-0059-73a5-88a8-4018f5fdedb5",
        "01a24d29-008d-7050-a138-95a7bc744e7b",
        "01a24d29-00c1-7c8b-a7bb-e585e587ff13",
        "01a24d29-00f5-789f-b662-9457d40948c2",
        "01a24d29-0128-77fc-b07f-8c2b170a1e64",
        "01a2c1aa-11fc-7728-8823-9345f5cb9ff4",
        "01a2c1aa-1b5e-785f-9307-d649cce19961",
    ],
    "CONTENT": [
        "01a2c1aa-b191-71b6-b68b-54a6a8a0d6f1",
        "01a2c1aa-f792-7039-b0e0-2c2b77882533",
        "01a2c1aa-dc87-74e7-8b2e-4390a6279365",
        "01a2b632-100f-732b-be7a-288ee3be42d3",
        "01a2b632-1028-7adb-8071-decc9f312ff0",
        "01a2b632-1042-7110-a134-abf4a555c914",
        "01a2b632-105b-7947-a399-aa136b6c6c59",
        "01a2b632-1074-7daa-adad-78c60653d104",
        "01a2b632-108f-7426-bfcf-1f3b5ecfff7e",
        "01a2b632-10a7-7790-b4d1-28d89594b6ed",
        "01a2b632-10c0-77a2-bd56-36f0d6ca2d67",
        "01a2b632-10d9-7ab7-9a64-4fc6dda8ef94",
        "01a2c1aa-9f01-719d-be3d-dfb492a357ab",
        "01a2c1aa-a874-71ae-84ec-aba5798f56e9",
        "01a2c1aa-c6a5-7058-acdd-09ce46c0fc08",
    ],
    "REMED": [
        "01a2c1ad-e7a9-71bd-b099-33120073ff14",
        "01a2c1ad-dd6e-7ef0-9ecd-db549e428f0b",
        "01a2c1ad-fcfc-75f3-9493-79a83888800c",
        "01a2c1ae-1111-7466-99d7-6a6ff0ede08b",
        "01a2c1ae-252f-7c22-b759-d17937c80271",
        "01a2c1ae-3a05-731a-8613-241bff34a22d",
        "01a2c1ae-50e1-7c0c-a269-c6c1265eecea",
        "01a2c1ae-6a28-718b-be15-d2532436374f",
        "01a2c1ae-8427-727d-895b-99ca809d7371",
        "01a2c1ae-9984-7adc-ae20-61fceedbe044",
        "01a2c1ae-b04a-7cc8-acf9-fbf0dac42f57",
        "01a2c1ae-c41e-7ce2-83d4-7abdb1cf431c",
        "01a2c53b-aa36-7aa9-95ac-8fdf748d015d",
        "01a2c19f-226b-7703-8513-429b546970ab",
        "01a2c19f-2286-71ff-8061-9579238a0d40",
        "01a2c19f-22a2-7ef9-b4dc-7890e8547994",
        "01a2c19f-22bc-770f-bbf4-7a438b600570",
        "01a2c19f-22d8-77d4-9479-add734fe1866",
        "01a2c19f-22f0-7df9-8cd0-7c517e4e1d26",
        "01a2c19f-2309-79eb-ae6b-c36ff43394c8",
        "01a2c19f-2322-7260-927a-d3706d98ffd2",
        "01a2c19f-233b-7165-8495-8b65926c5519",
        "01a2c1ad-c055-7c0e-a41c-80f0ff1d4279",
        "01a2c1ad-c924-74f2-809d-befd71ef2605",
    ],
}
# The snapshot checks every manifest declares: (id suffix, check, severity).
SNAPSHOT_CHECKS = [
    ("project", "project", "P0"),
    ("baseline", "project_baseline", "P0"),
    ("contract", "contract", "P0"),
    ("review", "review", "P0"),
    ("waivers", "waivers", "P0"),
    ("pi-cadence", "pi_cadence", "P0"),
    ("wsjf", "wsjf", "P0"),
    ("demo-credits", "demo_credits", "P0"),
    ("product", "product_findings", "P0"),
    ("artefact-standard", "artefact_standard", "P1"),
    ("rework", "rework_resolution", "P0"),
    ("scope-coverage", "scope_coverage", "P0"),
    ("benefit-measurement", "benefit_measurement", "P1"),
]
# Check rows that a manifest declares outside gate_checks.
UNGATED_CHECKS = {"CONTENT": ["PIN.1", "PIN.2"]}
# What each CONTENT pin claims, before the list of tests its description names.
CONTENT_PIN_CLAIMS = {
    "CONTENT.1": "a content spec is valid at /2 and legacy /1 stays accepted",
    "CONTENT.2": "claims trace to pinned evidence and corrections supersede",
    "CONTENT.3": "benchmarks and leaderboards carry caveats and never an official rank",
    "CONTENT.4": "figures carry source-to-render provenance and freshness",
    "CONTENT.5": "deterministic checks gate copy, evidence, SEO/a11y and links",
    "CONTENT.6": "browser QA produces a report that gates delivery",
    "CONTENT.7": (
        "build/verify runs in a sandbox and delivery opens exactly one PR and never "
        "merges"
    ),
    "CONTENT.8": "the website adapter emits the renderer contract and keeps the W1 seam",
    "CONTENT.9": "a newsletter issue sends only behind a distinct approval and suppression",
    "CONTENT.10": "a video-input pack hands off to the video studio without rendering",
    "CONTENT.11": (
        "the blog programme is reused unchanged and other multimedia shares the asset "
        "plan"
    ),
    "CONTENT.13": "a deterministic vertical slice proves the pipeline end to end",
}
# The description of the one pin check of BLOG-PROGRAMME and of REMED: it says what the pin proves,
# and T0CL.2 reads the claimed scenarios from it.
PROJECT_PIN_DESCRIPTIONS = {
    "BLOG-PROGRAMME": (
        "the BLOG-PROGRAMME behavioural scenarios svc-32.1 to svc-32.4 (blog_start, "
        "blog_render, blog_publish, blog_verify_retrieval) ran green in CI at the "
        "implementation merge SHA bded11bbf2ad (run 52526366282) and the recorded "
        "gate-evidence/v1 pin binds their test and source digests"
    ),
    "REMED": (
        "the REMED behavioural scenario REMED.1 (branch_model.sh BM.1) and the CODET.8 "
        "repo-read test behind REMED.11 (keybind_gap_coding_toolkit) ran green in CI at "
        "the main merge SHA ccadabac0b9f (run 52672690626) and the recorded "
        "gate-evidence/v1 pin binds their test and source digests; REMED.2 to REMED.10 "
        "are not proven by this pin"
    ),
}
# The proof harness row of every scenario without a CONTENT pin: (kind, spec).
PROOF_ROWS = {
    "BLOG-PROGRAMME.1": (
        "unittest",
        "scripts/ci/tests/test_audit_blog_programme.py::CapabilityManifestTests.test_mani"
        "fest_discharges_the_gate"
    ),
    "BLOG-PROGRAMME.2": (
        "unittest",
        "scripts/ci/tests/test_audit_blog_programme.py::ProvenanceGapTests.test_p2_proven"
        "ance_gap_is_recorded_open"
    ),
    "BLOG-PROGRAMME.3": (
        "unittest",
        "scripts/ci/tests/test_audit_blog_programme.py::StatusTruthTests.test_live_status"
        "_held_open_with_gaps_recorded"
    ),
    "svc-32.1": (
        "rust",
        "crates/actions/tests/blog_start.rs::brief_document_attached,crates/actions/tests"
        "/blog_start.rs::replay_returns_same_ids"
    ),
    "svc-32.2": (
        "rust",
        "crates/actions/tests/blog_render.rs::seven_beats_render_into_the_article_shape,c"
        "rates/actions/tests/blog_render.rs::unregistered_citation_refused"
    ),
    "svc-32.3": (
        "rust",
        "crates/actions/tests/blog_publish.rs::one_pr_no_merge"
    ),
    "svc-32.4": (
        "rust",
        "crates/actions/tests/blog_verify_retrieval.rs::unmerged_refused_queued_unverifie"
        "d,crates/actions/tests/blog_verify_retrieval.rs::reads_merge_sha"
    ),
    "CONTENT.12": (
        "script",
        "python3 -I scripts/ci/check-content-plan.py --continuity"
    ),
    "REMED.1": (
        "harness",
        "scripts/ci/tests/branch_model.sh:BM.1"
    ),
    "REMED.2": (
        "harness",
        "scripts/ci/tests/work_package_lineage.sh:WPPR.3"
    ),
    "REMED.3": (
        "harness",
        "scripts/ci/tests/project_board.sh:PB.1"
    ),
    "REMED.4": (
        "harness",
        "scripts/ci/tests/wp_titles.sh:WPT.1"
    ),
    "REMED.5": (
        "py",
        "scripts/ci/tests/test_queue_sweep.py::SelectSuperseded.test_ruleset_gate_require"
        "s_headgreen_build_1_and_fails_closed"
    ),
    "REMED.6": (
        "cmd",
        "ok: programme-plan Ready::python3 -I scripts/ci/tests/programme_plan_ready.py"
    ),
    "REMED.7": (
        "harness",
        "scripts/ci/tests/owner_decisions_record.sh:ODREC.6"
    ),
    "REMED.8": (
        "cmd",
        "ok: P1.1::python3 -I scripts/ci/tests/test_claude_code_setup_docs.py P1.1"
    ),
    "REMED.9": (
        "harness",
        "scripts/ci/tests/seed_rebaseline.sh:A3SEED.1"
    ),
    "REMED.10": (
        "harness",
        "scripts/ci/tests/wave2_acceptance_truth.sh:W2BEH.4"
    ),
    "REMED.11": (
        "cmd",
        "ok: CODET.8 literal tag::grep -qF '@verify=CODET.8' crates/actions/tests/keybind"
        "_gap_coding_toolkit.rs && echo 'ok: CODET.8 literal tag on the keybind_gap_codin"
        "g_toolkit test'"
    ),
}
# The one CI evidence pin of BLOG-PROGRAMME and of REMED: (filters, merge SHA).
PROJECT_PINS = {
    "BLOG-PROGRAMME": (
        [
            "crates/actions/tests/blog_start.rs::brief_document_attached",
            "crates/actions/tests/blog_start.rs::replay_returns_same_ids",
            "crates/actions/tests/blog_render.rs::seven_beats_render_into_the_article_shape",
            "crates/actions/tests/blog_render.rs::unregistered_citation_refused",
            "crates/actions/tests/blog_publish.rs::one_pr_no_merge",
            "crates/actions/tests/blog_verify_retrieval.rs::unmerged_refused_queued_unverified",
            "crates/actions/tests/blog_verify_retrieval.rs::reads_merge_sha",
        ],
        "bded11bbf2ad623bb4795051c840d6cbc58665a5",
    ),
    "REMED": (
        [
            "scripts/ci/tests/branch_model.sh::BM.1",
            "crates/actions/tests/keybind_gap_coding_toolkit.rs"
            "::codet_8_fresh_agent_reads_a_repo_file_and_answers_from_it",
        ],
        "ccadabac0b9fcf760b311d175358786bdd0d6c0a",
    ),
}
CONTENT_PIN_MERGE_SHA = "ccadabac0b9fcf760b311d175358786bdd0d6c0a"
RUST_ROW_ID = "CONTENT.1"
RUST_ROW_FILE = "crates/actions/tests/content_spec.rs"
RUST_ROW_FN = "spec_v2_and_legacy_v1"
# The offline harness scenarios each CONTENT row runs before its pin.
CONTENT_HARNESS_CALLS = {
    "CONTENT.4": [
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.1"),
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.2"),
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.3"),
    ],
    "CONTENT.5": [
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.4"),
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.5"),
    ],
    "CONTENT.6": [
        ("scripts/ci/tests/content_wp3.sh", "contentwp3.1"),
        ("scripts/ci/tests/content_wp3.sh", "contentwp3.2"),
        ("scripts/ci/tests/content_wp3.sh", "contentwp3.3"),
    ],
    "CONTENT.7": [
        ("scripts/ci/tests/content_wp3.sh", "contentwp3.4"),
        ("scripts/ci/tests/content_wp3.sh", "contentwp3.5"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.4"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.5"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.6"),
    ],
    "CONTENT.8": [
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.1"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.2"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.3"),
    ],
    "CONTENT.9": [
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.8"),
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.9"),
    ],
    "CONTENT.10": [
        ("scripts/ci/tests/content_wp4.sh", "contentwp4.10"),
    ],
    "CONTENT.11": [
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.6"),
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.7"),
        ("scripts/ci/tests/content_wp2.sh", "contentwp2.8"),
    ],
    "CONTENT.13": [
        ("scripts/ci/tests/content_wp5.sh", "contentwp5.6"),
        ("scripts/ci/tests/content_wp5.sh", "contentwp5.7"),
    ],
}
# The tests each CONTENT row must find in the CI evidence pin, as <file stem>::<fn>.
CONTENT_PIN_TESTS = {
    "CONTENT.1": ["content_spec::spec_v2_and_legacy_v1"],
    "CONTENT.2": ["content_evidence::ledger_trace_and_supersedes"],
    "CONTENT.3": [
        "content_benchmarks::benchmark_record_paired_and_comparability",
        "content_benchmarks::leaderboard_snapshot_official_rank_false",
    ],
    "CONTENT.4": [
        "media_content_render::mermaid_and_html_render_extensions",
        "content_figures::chart_from_ledger_records_plan",
        "content_figures::provenance_freshness_svg_safety",
    ],
    "CONTENT.5": [
        "content_checks::copy_evidence_seo_link",
        "content_checks::clean_content_passes_with_checklist_version",
    ],
    "CONTENT.6": [
        "content_qa::qa_page_runner_viewport_matrix",
        "content_qa::qa_report_and_gate",
        "content_qa::qa_plan_sha_gate",
    ],
    "CONTENT.7": [
        "content_build_verify::sandbox_profile_only",
        "content_build_verify::report_and_changed_outputs",
        "content_delivery::commit_adopts_plan_bounded_retry",
        "content_delivery::build_verify_one_pr_no_merge",
        "content_delivery::status_approval_merge_cleanup",
    ],
    "CONTENT.8": [
        "content_website_adapter::manifest_body_assets_handoff",
        "content_website_adapter::w1_publish_seam_stays_unchanged",
        "content_website_adapter::contract_fixture_pinned_commit",
    ],
    "CONTENT.9": [
        "content_newsletter::issue_preview_and_qa",
        "content_newsletter::approval_gated_send_no_transport",
    ],
    "CONTENT.10": ["content_video_inputs::pack_handoff_without_render"],
    "CONTENT.11": ["content_multimedia_assets::shared_asset_plan_and_checks"],
    "CONTENT.13": [
        "content_e2e::deterministic_vertical_slice",
        "content_e2e::orchestration_slice_proof",
    ],
}


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def load_plan() -> dict:
    return json.loads(PLAN.read_text(encoding="utf-8"))


def plan_project(plan: dict, key: str) -> dict:
    return [p for p in plan["projects"] if p["key"] == key][0]


def plan_deliverable(plan: dict, key: str) -> dict:
    return [
        n for n in plan["wbs_nodes"]
        if n.get("project_key") == key and n.get("kind") == "deliverable"
    ][0]


def manifest_path(key: str) -> pathlib.Path:
    return ROOT / "acceptance" / "programme" / f"{key}.toml"


def load_manifest(key: str) -> dict:
    return tomllib.loads(manifest_path(key).read_text(encoding="utf-8"))


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_bcmc", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def plan_scope_items(plan: dict, key: str) -> list[tuple[str, str]]:
    """The plan's requirements, deliverable and declared outputs of one project."""
    proj = plan_project(plan, key)
    return (
        [("requirement", str(req)) for req in proj["requirements"]]
        + [("output", str(plan_deliverable(plan, key)["id"]))]
        + [("output", str(output)) for output in proj["declared_outputs"]]
    )


def named_gaps(raw: str) -> set[str]:
    """The id that starts each list line of the manifest's `# OPEN GAP:` comment paragraphs."""
    names: set[str] = set()
    inside = False
    for line in raw.splitlines():
        if not line.startswith("# ") or line.startswith("# ──"):
            inside = False
            continue
        if line.startswith("# OPEN GAP:"):
            inside = True
        listed = re.match(r"#   (\S+)", line)
        if inside and listed:
            names.add(listed.group(1))
    return names


def pin_call(key: str, check_id: str, filters: list[str], merge_sha: str) -> str:
    listed = " ".join(f"--filter '{item}'" for item in filters)
    return (
        f"python3 -I scripts/verify-project.py --ci-evidence-pin {key} --check-id {check_id} "
        f"{listed} --merge-sha {merge_sha}"
    )


def content_filters(identifier: str) -> list[str]:
    return [
        "crates/actions/tests/{}.rs::{}".format(*test.split("::"))
        for test in CONTENT_PIN_TESTS[identifier]
    ]


def content_command(identifier: str) -> str:
    """The whole command of one Rust-backed CONTENT row."""
    lines = ["set -e"]
    lines += [
        f"bash {script} {scenario}"
        for script, scenario in CONTENT_HARNESS_CALLS.get(identifier, [])
    ]
    tests = " + ".join(f"test(={test})" for test in CONTENT_PIN_TESTS[identifier])
    pin = pin_call("CONTENT", identifier, content_filters(identifier), CONTENT_PIN_MERGE_SHA)
    lines += [
        'if [ "${CONVEYOR_ALLOW_LOCAL_COMPILE:-0}" = 1 ]; then',
        "  cargo nextest run --no-tests=fail --locked --color never -p conveyor-actions "
        f"--test integration -E '{tests}'",
        "else",
        f"  {pin} || {{",
        "    rc=$?",
        f'    if [ "$rc" -eq 3 ]; then echo "{identifier}: not executed — local Rust compilation '
        "is withheld (owner direction 2026-11-20) and no CI evidence pin is recorded for "
        'CONTENT"; fi',
        "    exit 1",
        "  }",
        "fi",
    ]
    return "\n".join(lines)


def expected_checks(key: str) -> dict[str, dict]:
    """Every [[check]] row of one manifest; only a CI evidence pin row carries its description."""
    rows = {
        f"{key}-{suffix}": {"check": check, "severity": severity}
        for suffix, check, severity in SNAPSHOT_CHECKS
    }
    rows[f"{key}-baseline"]["require_approved"] = True
    commands = {}
    descriptions = {}
    if key == "CONTENT":
        rows["CONTENT-project"]["status"] = "active"
        commands = {identifier: content_command(identifier) for identifier in CONTENT_PIN_TESTS}
        descriptions = {
            identifier: f"{CONTENT_PIN_CLAIMS[identifier]}: the CI run pinned in "
            f"docs/evidence/rework/CONTENT/ci-evidence.json passed {', '.join(tests)}"
            for identifier, tests in CONTENT_PIN_TESTS.items()
        }
        commands["CONTENT.12"] = "python3 -I scripts/ci/check-content-plan.py --continuity"
        commands["CONTENT-plan"] = "python3 -I scripts/ci/check-content-plan.py --definition"
        for identifier in UNGATED_CHECKS["CONTENT"]:
            commands[identifier] = f"bash scripts/ci/tests/merqi_ci_evidence_pin.sh {identifier}"
    else:
        if key == "BLOG-PROGRAMME":
            commands[f"{key}-capability-gate"] = (
                "python3 -I scripts/check-blog-programme-gate.py --self-test"
            )
        filters, merge_sha = PROJECT_PINS[key]
        check_id = f"{key}-ci-evidence-pin"
        commands[check_id] = pin_call(key, check_id, filters, merge_sha)
        descriptions[check_id] = PROJECT_PIN_DESCRIPTIONS[key]
    for identifier, command in commands.items():
        rows[identifier] = {"kind": "command", "severity": "P0", "command": command}
    for identifier, description in descriptions.items():
        rows[identifier]["description"] = description
    return {identifier: {"id": identifier, **row} for identifier, row in rows.items()}


def checks_problem(key: str, manifest: dict) -> str:
    """Why the [[check]] rows or gate_checks are not the expected ones; empty when they are."""
    expected = expected_checks(key)
    rows = manifest.get("check") or []
    ids = [str(row.get("id")) for row in rows]
    if sorted(ids) != sorted(expected):
        return f"check ids differ from the expected ones: {sorted(set(ids) ^ set(expected)) or 'a duplicate id'}"
    for row in rows:
        want = expected[str(row["id"])]
        have = {
            field: value for field, value in row.items() if field != "description" or field in want
        }
        for field in sorted(set(want) | set(have)):
            if have.get(field) != want.get(field):
                return (
                    f"{row['id']} has {field} {have.get(field)!r}, expected {want.get(field)!r}"
                )
    gates = [str(item) for item in (manifest.get("project") or {}).get("gate_checks") or []]
    wanted = sorted(set(expected) - set(UNGATED_CHECKS.get(key, ())))
    if sorted(gates) != wanted:
        return f"gate_checks differ from the expected ones: {sorted(set(gates) ^ set(wanted)) or 'a duplicate id'}"
    return ""


def scope_problem(key: str, manifest: dict, raw: str, plan: dict) -> str:
    """Why the scope map or its named gaps are wrong; empty when they are right."""
    allowed = SUBJECT_ROWS[key]
    scope = manifest.get("scope") or []
    if not isinstance(scope, list):
        return "scope is not a list of [[scope]] rows"
    seen = set()
    for row in scope:
        if set(row) != {"kind", "id", "scenarios"}:
            return f"scope row has fields {sorted(row)}"
        item = (row["kind"], row["id"])
        if item in seen:
            return f"maps {item[0]} {item[1]} more than once"
        seen.add(item)
        if item not in allowed:
            return f"maps {item[0]} {item[1]}, but no scenario tests its whole subject"
        if row["scenarios"] != allowed[item]:
            return f"maps {item[0]} {item[1]} to {row['scenarios']}; only {allowed[item]} test it"
    missing = sorted(set(allowed) - seen)
    if missing:
        return f"no [[scope]] row maps {missing[0][0]} {missing[0][1]}"
    gaps = named_gaps(raw)
    items = plan_scope_items(plan, key) + [("output", node) for node in LIVE_NODES[key]]
    for item in items:
        if item in allowed:
            if item[1] in gaps:
                return f"both maps {item[1]} and names it as an open gap"
        elif item[1] not in gaps:
            return f"does not name its unmapped {item[0]} {item[1]} as an open gap"
    return ""


def expected_proof_row(identifier: str) -> tuple[str, str]:
    """The (kind, spec) of one scenario's proof harness row."""
    if identifier not in CONTENT_PIN_TESTS:
        return PROOF_ROWS[identifier]
    calls: dict[str, list[str]] = {}
    for script, scenario in CONTENT_HARNESS_CALLS.get(identifier, []):
        calls.setdefault(script, []).append(scenario)
    harness = "+".join(f"{script}:{','.join(ids)}" for script, ids in calls.items())
    return "pin", f"{harness};{','.join(content_filters(identifier))}"


def proof_problem(key: str, proof: str) -> str:
    """Why the project's proof harness rows are not the expected ones; empty when they are."""
    if key == "CONTENT":
        sha = re.findall(r'^CONTENT_PIN_MERGE_SHA="([^"]*)"$', proof, re.M)
        if sha != [CONTENT_PIN_MERGE_SHA]:
            return f"the proof harness pins merge SHA {sha}, expected {CONTENT_PIN_MERGE_SHA}"
    block = re.findall(r"^ROWS=\(\n(.*?)\n\)$", proof, re.M | re.S)
    if len(block) != 1:
        return f"the proof harness has {len(block)} ROWS tables, expected 1"
    rows = [line.strip().strip('"').split("|") for line in block[0].splitlines()]
    ids = [row[0] for row in rows]
    wanted = [sid for other in EXPECTED if PROOFS[other] == PROOFS[key] for sid in EXPECTED[other]]
    if sorted(ids) != sorted(wanted):
        return f"the proof harness has rows for {sorted(ids)}, expected {sorted(wanted)}"
    for row in rows:
        if row[0] in EXPECTED[key] and tuple(row[1:3]) != expected_proof_row(row[0]):
            return (
                f"the proof harness has row {row[1:3]} for {row[0]}, "
                f"expected {list(expected_proof_row(row[0]))}"
            )
    return ""


def manifest_problem(key: str, raw: str, proof: str, plan: dict) -> str:
    """The first reason to refuse one manifest; empty when it is acceptable."""
    try:
        manifest = tomllib.loads(raw)
    except tomllib.TOMLDecodeError as error:
        return f"is not valid TOML: {error}"
    project = manifest.get("project") or {}
    if project.get("key") != key:
        return f"manifest key is {project.get('key')!r}"
    if project.get("evidence_class") != "behavioural":
        return f"evidence_class is {project.get('evidence_class')!r}, expected behavioural"
    rows = manifest.get("scenario") or []
    ids = [str(row.get("id") or "") for row in rows]
    if sorted(ids) != sorted(EXPECTED[key]):
        return f"scenario ids are {sorted(ids)}, expected {sorted(EXPECTED[key])}"
    for row in rows:
        if row.get("command") != f"bash {PROOFS[key]} {row['id']}":
            return f"{row['id']} command {row.get('command')!r} does not run the proof harness"
    if key in KEYS and "Prior ids: none dropped" not in raw:
        return "does not record that no prior id was dropped"
    return (
        checks_problem(key, manifest)
        or scope_problem(key, manifest, raw, plan)
        or proof_problem(key, proof)
    )


# ── the negative controls: every tampered copy must be refused for its own reason ─────────


def scope_row(kind: str, ref: str, scenario: str) -> str:
    return f'\n[[scope]]\nkind = "{kind}"\nid = "{ref}"\nscenarios = ["{scenario}"]\n'


def pin_controls(key: str, check_id: str, raw: str) -> list[tuple[str, str, str]]:
    """Tampered copies of one pin row: (name, manifest text, expected reason)."""
    row = [c for c in tomllib.loads(raw)["check"] if c["id"] == check_id][0]
    command = row["command"]
    first = re.search(r" --filter '[^']*'", command).group(0)
    sha = re.search(r"--merge-sha (\w+)", command).group(1)
    variants = {
        "wrong check id": command.replace(f"--check-id {check_id}", "--check-id X"),
        "wrong filter": command.replace(first, " --filter 'crates/actions/tests/x.rs::x'"),
        "dropped filter": command.replace(first, ""),
        "wrong merge SHA": command.replace(sha, "b" * 40),
        "no merge SHA": command.replace(f" --merge-sha {sha}", ""),
        "exit 0 before the pin": f"exit 0\n{command}",
        "exit 0 after the pin": f"{command}\nexit 0",
        "masked pin": f"{command} || true",
        "command true": "true",
    }
    if "    exit 1\n" in command:
        variants["pin failure exits 0"] = command.replace("    exit 1\n", "    exit 0\n")
    start = raw.index(f'[[check]]\nid = "{check_id}"\n')
    end = raw.find("\n[[", start + 1)
    end = len(raw) if end < 0 else end
    controls = []
    for name, variant in variants.items():
        body = f'[[check]]\nid = "{check_id}"\nkind = "command"\nseverity = "P0"\ncommand = {json.dumps(variant)}\n'
        controls.append((f"{check_id}: {name}", raw[:start] + body + raw[end:], f"{check_id} has command"))
    block = raw[start:end]
    controls.append((
        f"{check_id}: severity P2",
        raw[:start] + block.replace('severity = "P0"', 'severity = "P2"') + raw[end:],
        f"{check_id} has severity",
    ))
    controls.append((
        f"{check_id}: description claims every scenario",
        raw[:start]
        + re.sub(r'^description = .*$', f'description = "the {key} behavioural scenarios ran green"', block, flags=re.M)
        + raw[end:],
        f"{check_id} has description",
    ))
    controls.append((f"{check_id}: row twice", raw + "\n" + block + "\n", "check ids differ"))
    controls.append((f"{check_id}: row removed", raw[:start] + raw[end:], "check ids differ"))
    controls.append((
        f"{check_id}: out of gate_checks",
        re.sub(rf'^(gate_checks = .*?)(?:, "{re.escape(check_id)}"|"{re.escape(check_id)}", )', r"\1", raw, count=1, flags=re.M),
        "gate_checks differ",
    ))
    return controls


def controls(key: str, raw: str, plan: dict) -> list[tuple[str, str, str]]:
    first = EXPECTED[key][0]
    result = []
    items = plan_scope_items(plan, key) + [("output", node) for node in LIVE_NODES[key]]
    for kind, ref in items:
        if (kind, ref) in SUBJECT_ROWS[key]:
            continue
        result.append((f"{ref} mapped", raw + scope_row(kind, ref, first), f"maps {kind} {ref}, but"))
        dropped = re.sub(rf"^#   {re.escape(ref)}(?=\s)", "#   x", raw, flags=re.M)
        result.append((f"{ref} gap dropped", dropped, f"does not name its unmapped {kind} {ref} "))
    requirement = [ref for kind, ref in items if kind == "requirement"][-1]
    result.append(("kind alias", raw + scope_row("requirements", requirement, first), "maps requirements"))
    result.append((
        "ref instead of id",
        raw + scope_row("requirement", requirement, first).replace("\nid =", "\nref ="),
        "scope row has fields",
    ))
    for (kind, ref), scenarios in SUBJECT_ROWS[key].items():
        right = scope_row(kind, ref, scenarios[0])
        wrong = scope_row(kind, ref, first)
        at = raw.index("\n[[scope]]\n") + 1
        result += [
            (f"{ref} duplicate, wrong first", raw[:at] + wrong.lstrip() + "\n" + raw[at:], f"maps {kind} {ref} to"),
            (f"{ref} duplicate, wrong last", raw + wrong, f"maps {kind} {ref} more than once"),
            (f"{ref} unmapped", raw.replace(right.lstrip(), "", 1), f"no [[scope]] row maps {kind} {ref}"),
        ]
    pins = sorted(CONTENT_PIN_TESTS) if key == "CONTENT" else [f"{key}-ci-evidence-pin"]
    for check_id in pins:
        result += pin_controls(key, check_id, raw)
    return result


def guard(identifier: str, key: str, plan: dict) -> int:
    """Accept the committed manifest, refuse every tampered copy; the number of copies refused."""
    path = manifest_path(key)
    if not path.is_file():
        fail(f"{identifier} no manifest at acceptance/programme/{key}.toml")
    raw = path.read_text(encoding="utf-8")
    proof = (ROOT / PROOFS[key]).read_text(encoding="utf-8")
    problem = manifest_problem(key, raw, proof, plan)
    if problem:
        fail(f"{identifier} {key} {problem}")
    if manifest_problem(key, raw + "\n# x\n", proof, plan):
        fail(f"{identifier} {key} a harmless comment is refused")
    tampered = [(name, text, proof, reason) for name, text, reason in controls(key, raw, plan)]
    for sid in EXPECTED[key]:
        kind, spec = expected_proof_row(sid)
        for name, row in (("echo ok", f"{sid}|cmd|ok::echo ok|"), ("true", f"{sid}|script|true|")):
            replaced = proof.replace(f"{sid}|{kind}|{spec}|", row)
            tampered.append((f"harness {sid}: {name}", raw, replaced, "the proof harness has row "))
    if key == "CONTENT":
        tampered += [
            ("harness merge SHA", raw, proof.replace(CONTENT_PIN_MERGE_SHA, "b" * 40), "the proof harness pins"),
            ("harness filter", raw, proof.replace("content_e2e.rs::orchestration_slice_proof", "content_e2e.rs::x"), "the proof harness has row "),
        ]
    for name, text, harness, reason in tampered:
        if (text, harness) == (raw, proof):
            fail(f"{identifier} {key} control `{name}` changes nothing")
        problem = manifest_problem(key, text, harness, plan)
        if reason not in problem:
            fail(f"{identifier} {key} control `{name}` was not refused with `{reason}`: {problem or 'accepted'}")
    return len(tampered)


# ── BCMC.1 — each manifest declares only executable scenarios and maps its scope ──────────


def scenario_bcmc1() -> None:
    plan = load_plan()
    counts = {key: guard("BCMC.1", key, plan) for key in KEYS}
    ok(
        "BCMC.1",
        "the BLOG-PROGRAMME and CONTENT manifests declare their behavioural scenarios bound to the "
        "proof harness and exactly the expected harness rows, checks, commands, severities, pin "
        "descriptions and gate_checks, map "
        "only the scope items whose whole subject a scenario tests, and name every other "
        "requirement, deliverable, declared output and live node as an open gap; "
        + ", ".join(f"{count} tampered copies of {key}" for key, count in counts.items())
        + " refused",
    )


# ── BCMC.4 — the same guard for REMED ─────────────────────────────────────────────────────


def scenario_bcmc4() -> None:
    count = guard("BCMC.4", "REMED", load_plan())
    ok(
        "BCMC.4",
        "the REMED manifest declares exactly the expected scenarios, harness rows, checks, "
        "commands, severities, pin description and gate_checks, maps no scope item that a scenario tests only in part, and names every "
        f"requirement, deliverable and live node as an open gap; {count} tampered copies refused",
    )


# ── BCMC.2 — every declared scenario command runs at HEAD and binds its proof ─────────────


def scenario_bcmc2() -> None:
    for key in KEYS:
        manifest = load_manifest(key)
        rows = manifest.get("scenario") or []
        if not rows:
            fail(f"BCMC.2 {key} manifest declares no [[scenario]] row")
        for row in rows:
            sid = str(row.get("id"))
            argv = str(row.get("command") or "").split(" ")
            if argv[:1] != ["bash"] or len(argv) != 3:
                fail(f"BCMC.2 {key} {sid} command {row.get('command')!r} is not a bash harness command")
            completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
            if completed.returncode != 0:
                fail(f"BCMC.2 {key} {sid} command exited {completed.returncode}: {completed.stdout}{completed.stderr}")
            if f"ok: {sid}" not in completed.stdout:
                fail(f"BCMC.2 {key} {sid} command printed no `ok: {sid}` line: {completed.stdout!r}")

    unknown = subprocess.run(
        ["bash", PROOF, "NOPE.1"], cwd=ROOT, capture_output=True, text=True,
    )
    if unknown.returncode != 2:
        fail(f"BCMC.2 an unknown filter exited {unknown.returncode}, expected 2")

    with tempfile.TemporaryDirectory(prefix="bcmc2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True)
        for relative in (PROOF, "scripts/ci/gate_evidence.py"):
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        test_file = base / RUST_ROW_FILE
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(
            f"#[ignore]\nasync fn {RUST_ROW_FN}() {{}}\n", encoding="utf-8"
        )
        ignored = subprocess.run(
            ["bash", PROOF, RUST_ROW_ID], cwd=base, capture_output=True, text=True,
        )
        if ignored.returncode == 0 or "is #[ignore]d" not in ignored.stdout:
            fail(f"BCMC.2 an ignored named test was not refused: {ignored.stdout}{ignored.stderr}")
        test_file.write_text("async fn some_other_test() {}\n", encoding="utf-8")
        missing = subprocess.run(
            ["bash", PROOF, RUST_ROW_ID], cwd=base, capture_output=True, text=True,
        )
        if missing.returncode == 0 or "does not define" not in missing.stdout:
            fail(f"BCMC.2 a missing named test was not refused: {missing.stdout}{missing.stderr}")
    ok(
        "BCMC.2",
        "every BLOG-PROGRAMME/CONTENT manifest scenario command exits 0 and prints its ok line "
        "at HEAD; the proof harness refuses an unknown filter and a named test that is ignored "
        "or missing",
    )


# ── BCMC.3 — scope coverage fails on exactly the open gaps and passes once they are mapped ──


def required_scripts(module, key: str, manifest: dict) -> list[str]:
    scripts = [f"acceptance/programme/{key}.toml", PROOF]
    for script, _source in module._manifest_command_scripts(manifest):  # noqa: SLF001
        if script not in scripts:
            scripts.append(script)
    return scripts


def scenario_runs_receipt(key: str, manifest: dict, base: pathlib.Path, module, *, drop=None) -> dict:
    runs = []
    for index, row in enumerate(manifest.get("scenario") or [], start=1):
        sid = str(row.get("id"))
        if drop and sid == drop:
            continue
        runs.append(
            {
                "id": f"run-{index}",
                "command": str(row.get("command")),
                "status": "passed",
                "exit": 0,
                "scenario_keys": [sid],
            }
        )
    scenario_files = {}
    for relative in required_scripts(module, key, manifest):
        target = base / relative
        if not target.is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        scenario_files[relative] = sha256_file(target)
    return {
        "schema": "scenario-runs/v1",
        "project": key,
        "snapshot": {"git_sha": SNAPSHOT_SHA},
        "source_sha": SOURCE_SHA,
        "scenario_files": scenario_files,
        "runs": runs,
    }


def build_fixture(base: pathlib.Path) -> dict:
    plan = load_plan()
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    projects = []
    baselines = []
    for key in KEYS:
        proj = plan_project(plan, key)
        deliverable = plan_deliverable(plan, key)
        projects.append(
            {
                "key": key,
                "id": proj["id"],
                "programme_id": "prog-1",
                "status": "active",
                "meta": {"tranche": 0},
            }
        )
        register = [
            {
                "id": f"{key}-req-{req}",
                "code": req,
                "kind": "requirement",
                "title": req,
            }
            for req in proj["requirements"]
        ]
        baselines.append(
            {
                "id": f"baseline-{key}",
                "project_id": proj["id"],
                "kind": "scope",
                "approved_by": "approver-1",
                "taken_by": "taker-1",
                "snapshot": {
                    "frozen": True,
                    "project_id": proj["id"],
                    "register": register,
                    "wbs": [
                        {
                            "id": deliverable["id"],
                            "code": f"{key}-deliverable",
                            "kind": "deliverable",
                            "title": deliverable["title"],
                        }
                    ],
                },
            }
        )
    write_json(data / "programme.json", {"projects": projects})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": baselines})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-28T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    for key in KEYS:
        manifest_src = manifest_path(key)
        target = base / "acceptance" / "programme" / f"{key}.toml"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(manifest_src, target)
    proof_target = base / PROOF
    proof_target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / PROOF, proof_target)
    return data


def run_scope_coverage(module, base: pathlib.Path, key: str, manifest_doc: dict, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    return module.check_scope_coverage(snapshot, key, {})


def scenario_bcmc3() -> None:
    module = load_verify_project()
    plan = load_plan()
    with tempfile.TemporaryDirectory(prefix="bcmc3-") as tmp:
        base = pathlib.Path(tmp)
        build_fixture(base)
        for key in KEYS:
            manifest = load_manifest(key)
            receipt = scenario_runs_receipt(key, manifest, base, module)
            passed, detail = run_scope_coverage(module, base, key, manifest, receipt)
            proj = plan_project(plan, key)
            deliverable = plan_deliverable(plan, key)
            baseline = [
                (("requirement", req), f"requirement {req}: {req}") for req in proj["requirements"]
            ]
            baseline.append(
                (("output", deliverable["id"]), f"output {key}-deliverable: {deliverable['title']}")
            )
            gaps = [(item, label) for item, label in baseline if item not in SUBJECT_ROWS[key]]
            expected = "; ".join(
                f"baseline {label} maps to no @verify scenario (no matching [[scope]] row with scenarios)"
                for _item, label in gaps
            )
            if passed or detail != expected:
                fail(f"BCMC.3 {key} coverage must fail on exactly its open gaps: {detail}")

            # The fixture copy maps the open gaps, so a pass here shows that nothing else fails.
            mapped = dict(manifest)
            mapped["scope"] = list(manifest.get("scope") or []) + [
                {"kind": kind, "id": ref, "scenarios": [EXPECTED[key][0]]}
                for (kind, ref), _label in gaps
            ]
            passed, detail = run_scope_coverage(module, base, key, mapped, receipt)
            if not passed:
                fail(f"BCMC.3 {key} coverage failed on the fully mapped fixture copy: {detail}")
            if f"{len(baseline)} baseline item(s)" not in detail:
                fail(f"BCMC.3 {key} coverage detail is not {len(baseline)} items: {detail}")
            if f"{len(EXPECTED[key])} @verify scenario(s)" not in detail:
                fail(f"BCMC.3 {key} coverage detail is not {len(EXPECTED[key])} scenarios: {detail}")

            first_req = proj["requirements"][0]
            dropped = dict(mapped)
            dropped["scope"] = [
                row for row in mapped["scope"]
                if not (row.get("kind") == "requirement" and row.get("id") == first_req)
            ]
            failed, why = run_scope_coverage(module, base, key, dropped, receipt)
            if failed or f"requirement {first_req}" not in why:
                fail(f"BCMC.3 dropping the {first_req} scope row was not refused naming it: {why}")

            last_scenario = EXPECTED[key][-1]
            partial = scenario_runs_receipt(key, manifest, base, module, drop=last_scenario)
            failed, why = run_scope_coverage(module, base, key, mapped, partial)
            if failed or last_scenario not in why:
                fail(f"BCMC.3 dropping the {last_scenario} run was not refused naming it: {why}")
    ok(
        "BCMC.3",
        "check_scope_coverage fails for BLOG-PROGRAMME and CONTENT on exactly their unmapped "
        "requirements and deliverable, passes on a fixture copy that maps them, and then fails "
        "naming the requirement or scenario when a scope row or a run is removed",
    )


SCENARIOS = {"BCMC.1": scenario_bcmc1, "BCMC.2": scenario_bcmc2, "BCMC.3": scenario_bcmc3, "BCMC.4": scenario_bcmc4}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
