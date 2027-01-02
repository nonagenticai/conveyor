#!/usr/bin/env bash
# T11 (#4332) — Metrics and metering (AS-20): the behavioural @verify scenarios of the AS-20
# output and of each T11 baseline requirement, each bound to the Rust test(s) that prove it.
#
# svc-20.1..svc-20.4 are the AS-20 output's scenarios; con-05, con-06, con-07, rq-03, rq-09,
# rq-10, rq-13 and rq-14 are the requirement scenarios. A requirement scenario binds EVERY test
# in crates/** that carries the requirement's in-source @verify tag (T11-CON05.*, T11-RQ09.*,
# T11-RQ10.*, …), and rq-13 also binds the CADR.1-4 campaign-anchor tests. rq-08 is deliberately
# absent: recording usage for the `laya` judge is not built (see #4065).
#
# Offline: for every bound Rust test the harness asserts that the fn exists in its file, is
# attributed #[test] / #[tokio::test], is not #[ignore]d, and that its own attached
# attribute/comment block carries the exact @verify=<tag> (a tag that differs by suffix, e.g.
# T11-RQ09.1 against T11-RQ09.10, or one moved to another test does not match). It also scans
# crates/** for every tag with the requirement's prefix and refuses a tag that no scenario binds
# and a tag that appears more than once. The AS-20 scenarios require AS-20 to still declare them
# before a Scenario: line. The Rust proofs themselves run in preflight.yml / ci-public; this
# harness never compiles.
#
# Usage: bash scripts/ci/tests/t11_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the T11 manifest's [[scenario]] commands pass
#   (crates/actions/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
python3 -I - "$only" <<'PY'
from __future__ import annotations

import importlib.util
import pathlib
import re
import sys

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
AS_DOC = ROOT / "docs" / "plans" / "architecture" / "services" / "AS-20-metrics-and-metering.md"

# (id, file, fn, source tag or None, description)
SVC_ROWS = [
    (
        "svc-20.1",
        "crates/actions/tests/metrics.rs",
        "flow_recomputes_and_knowledge_rates_are_null_without_rows",
        None,
        "a flow metric recomputes from rows",
    ),
    (
        "svc-20.2",
        "crates/actions/tests/metrics.rs",
        "a_threshold_update_without_measured_evidence_is_refused",
        None,
        "a threshold change without measured evidence is refused",
    ),
    (
        "svc-20.3",
        "crates/actions/tests/metrics.rs",
        "reconciliation_is_exact_or_opens_an_incident",
        None,
        "a billing mismatch opens an incident",
    ),
    (
        "svc-20.4",
        "crates/store/tests/metrics_.rs",
        "usage_counts_only_the_reading_tenants_rows",
        "T11-SVC20.4",
        "a usage read is tenant-scoped",
    ),
]

# (id, tag prefix, [(file, fn, tag)], description)
# Every tag with `tag prefix` in crates/** must be bound here exactly once, and every bound
# test must carry its exact tag on its own attribute/comment block.
REQ_ROWS = [
    (
        "con-05",
        "T11-CON05.",
        [
            (
                "crates/api/tests/platform_provisioning.rs",
                "super_admin_only_and_the_create_sequence_writes_the_local_rows",
                "T11-CON05.1",
            ),
            (
                "crates/api/tests/platform_provisioning.rs",
                "a_provisioning_failure_writes_no_tenant_row",
                "T11-CON05.2",
            ),
        ],
        "tenant provisioning stays with the estate automation (every T11-CON05-tagged test: "
        "super-admin only and the create sequence writes local rows; a failed provision writes no "
        "tenant row)",
    ),
    (
        "con-06",
        "T11-CON06.",
        [
            (
                "crates/actions/tests/framework_targets.rs",
                "the_large_solution_level_stays_excluded",
                "T11-CON06.1",
            ),
        ],
        "the SAFe large-solution level stays excluded (T11-CON06.1)",
    ),
    (
        "con-07",
        "T11-CON07.",
        [
            (
                "crates/actions/tests/metrics.rs",
                "reconciliation_reads_billing_through_its_service_and_holds_no_database_link",
                "T11-CON07.1",
            ),
        ],
        "billing is read through its own service and conveyor holds no database link to it "
        "(T11-CON07.1; the no-shared-credentials clause is not asserted by this test)",
    ),
    (
        "rq-03",
        "T11-RQ03.",
        [
            (
                "crates/actions/tests/benefit_lifecycle.rs",
                "a_benefit_profile_without_any_one_of_the_six_field_groups_is_refused",
                "T11-RQ03.1",
            ),
        ],
        "a benefit without any one of the six field groups is refused (T11-RQ03.1)",
    ),
    (
        "rq-09",
        "T11-RQ09.",
        [
            ("crates/actions/tests/c1.rs", "an_instrument_edited_after_its_runs_measures_nothing", "T11-RQ09.1"),
            ("crates/actions/tests/c1.rs", "a_gain_outside_the_held_out_cases_is_not_adopted", "T11-RQ09.2"),
            ("crates/actions/tests/c1.rs", "a_gain_inside_the_recorded_noise_band_is_not_adopted", "T11-RQ09.3"),
            ("crates/actions/tests/c1.rs", "an_edited_instrument_is_measured_by_a_new_kata_with_a_new_baseline", "T11-RQ09.4"),
            ("crates/actions/tests/c1.rs", "an_added_or_deleted_case_is_undone_or_needs_a_new_version", "T11-RQ09.5"),
            ("crates/actions/tests/kata_benchmark.rs", "a_noise_band_is_no_second_judge_of_a_benchmark_kata", "T11-RQ09.6"),
            ("crates/actions/tests/c1.rs", "the_noise_band_follows_the_metrics_direction", "T11-RQ09.7"),
            ("crates/actions/tests/c1.rs", "an_unusable_noise_band_in_the_prediction_is_refused_at_open", "T11-RQ09.8"),
            ("crates/actions/tests/c1.rs", "an_open_kata_with_an_unusable_noise_band_is_not_adopted", "T11-RQ09.9"),
            ("crates/actions/tests/coach.rs", "a_coach_policy_with_an_unusable_noise_band_opens_no_kata", "T11-RQ09.10"),
            ("crates/actions/tests/c1.rs", "a_held_out_case_created_again_does_not_shrink_the_measurement", "T11-RQ09.11"),
            ("crates/actions/tests/c1.rs", "a_run_without_every_held_out_score_is_not_measured", "T11-RQ09.12"),
            ("crates/actions/tests/c1.rs", "a_finished_run_that_is_resumed_has_a_fresh_heartbeat", "T11-RQ09.13"),
            ("crates/actions/tests/lessons.rs", "a_lesson_with_an_unusable_noise_band_opens_no_kata", "T11-RQ09.15"),
            ("crates/actions/tests/demo_credit.rs", "a_retro_with_an_unusable_noise_band_does_not_close", "T11-RQ09.16"),
            ("crates/actions/tests/c1.rs", "a_run_without_every_planned_repetition_is_not_measured", "T11-RQ09.21"),
            ("crates/actions/tests/c1.rs", "a_result_that_waits_for_its_label_is_named_with_the_way_out", "T11-RQ09.22"),
            ("crates/actions/tests/c1.rs", "a_kata_is_measured_only_by_the_experiment_its_hypothesis_pinned", "T11-RQ09.25"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_needs_a_baseline_run_and_an_unused_candidate_label", "T11-RQ09.26"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_on_a_metric_no_grader_scores_is_refused", "T11-RQ09.27"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_waits_for_a_run_that_is_being_added", "T11-RQ09.28"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_without_a_pinned_experiment_is_not_measured", "T11-RQ09.29"),
            ("crates/actions/tests/c1.rs", "a_kata_whose_pinned_run_was_voided_is_closed_and_opened_again", "T11-RQ09.30"),
            ("crates/actions/tests/c1.rs", "a_candidate_label_belongs_to_one_open_kata", "T11-RQ09.32"),
            ("crates/actions/tests/c1.rs", "two_hypotheses_at_the_same_moment_do_not_share_a_label", "T11-RQ09.33"),
            ("crates/actions/tests/c1.rs", "a_regrade_or_a_climb_round_is_no_candidate", "T11-RQ09.34"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_refuses_a_baseline_that_cannot_be_measured", "T11-RQ09.35"),
            ("crates/actions/tests/c1.rs", "earlier_attempts_are_shown_to_the_person_who_approves", "T11-RQ09.36"),
            ("crates/actions/tests/c1.rs", "a_hypothesis_out_of_turn_is_refused_for_the_order", "T11-RQ09.37"),
            ("crates/actions/tests/c1.rs", "a_run_on_another_version_does_not_take_a_pinned_label", "T11-RQ09.38"),
            ("crates/actions/tests/kata_open.rs", "a_kata_without_a_noise_band_is_refused_and_names_it", "T11-RQ09.41"),
            ("crates/actions/tests/c1.rs", "an_open_kata_without_a_noise_band_is_not_adopted", "T11-RQ09.42"),
            ("crates/actions/tests/coach.rs", "a_coach_policy_without_a_noise_band_escalates", "T11-RQ09.43"),
            ("crates/actions/tests/lessons.rs", "a_lesson_without_a_noise_band_keeps_its_candidate", "T11-RQ09.44"),
            ("crates/actions/tests/demo_credit.rs", "a_retro_finding_without_a_noise_band_keeps_its_candidate", "T11-RQ09.45"),
            ("crates/actions/tests/c1.rs", "a_case_edited_and_restored_during_a_run_measures_nothing", "T11-RQ09.46"),
            ("crates/actions/tests/c1.rs", "a_held_out_result_without_its_instrument_measures_nothing", "T11-RQ09.47"),
            ("crates/store/tests/eval_slot.rs", "results_from_before_the_instrument_digest_keep_none", "T11-RQ09.50"),
        ],
        "the measured configuration change (every T11-RQ09-tagged test: frozen instrument, held-out "
        "cases and a noise band before adoption; configuration is an eval subject)",
    ),
    (
        "rq-10",
        "T11-RQ10.",
        [
            ("crates/actions/tests/metrics.rs", "a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold", "T11-RQ10.1"),
            ("crates/store/tests/rls_domain.rs", "metric_thresholds_are_tenant_isolated", "T11-RQ10.2"),
            ("crates/actions/tests/metrics.rs", "a_new_tenant_starts_with_the_platform_default_thresholds", "T11-RQ10.3"),
            ("crates/actions/tests/metrics.rs", "a_platform_default_is_no_way_around_the_evidence_rule", "T11-RQ10.4"),
            ("crates/actions/tests/metrics.rs", "a_platform_default_leaves_a_tenants_own_thresholds_alone", "T11-RQ10.5"),
            ("crates/actions/tests/metrics.rs", "an_unusable_platform_default_is_refused", "T11-RQ10.6"),
            ("crates/actions/tests/metrics.rs", "a_tenant_without_threshold_rows_has_no_level_until_it_writes_one", "T11-RQ10.7"),
            ("crates/actions/tests/metrics.rs", "a_simultaneous_first_threshold_keeps_every_default_out", "T11-RQ10.8"),
            ("crates/actions/tests/metrics.rs", "a_first_threshold_during_the_install_does_not_change_the_defaults", "T11-RQ10.9"),
        ],
        "tenant policy rows over code (every T11-RQ10-tagged test: versioned thresholds with platform "
        "defaults; a level moves only when the measured evidence crosses the recorded threshold)",
    ),
    (
        "rq-13",
        "T11-RQ13.",
        [
            (
                "crates/actions/tests/campaign_join.rs",
                "campaign_model_cost_rolls_up_to_its_project_and_programme_and_nowhere_else",
                "T11-RQ13.1",
            ),
            (
                "crates/actions/tests/campaign_join.rs",
                "campaign_create_refuses_a_project_not_in_the_named_programme",
                "CADR.1",
            ),
            (
                "crates/actions/tests/campaign_join.rs",
                "campaign_create_refuses_a_strategy_set_anchored_elsewhere",
                "CADR.2",
            ),
            (
                "crates/actions/tests/campaign_join.rs",
                "campaign_create_refuses_a_model_anchored_elsewhere",
                "CADR.3",
            ),
            (
                "crates/actions/tests/campaign_join.rs",
                "campaign_create_accepts_matching_programme_portfolio_and_model_anchors",
                "CADR.4",
            ),
        ],
        "a campaign is anchored to its programme and project and its model cost rolls up to them "
        "(T11-RQ13.1 + CADR.1-4); the SAFe WBS/cards registration is not built and is not claimed "
        "(#4068)",
    ),
    (
        "rq-14",
        "T11-RQ14.",
        [
            (
                "crates/store/tests/rls_domain.rs",
                "every_table_forces_tenant_row_level_security_or_is_listed_as_platform_data",
                "T11-RQ14.4",
            ),
        ],
        "every tenant table forces row-level security or is listed as platform data (T11-RQ14.4)",
    ),
]

TAG_TOKEN = re.compile(r"@verify=([A-Za-z0-9][A-Za-z0-9._:/-]*)")
FN_PATTERN = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(")
TEST_ATTR = re.compile(r"#\s*\[\s*(?:tokio::)?test\b", re.S)
IGNORE_ATTR = re.compile(r"#\s*\[\s*ignore\b", re.S)

_sources: dict[str, str | None] = {}
_gate_evidence = None
_tag_index: dict[str, list[str]] | None = None


def gate_evidence():
    global _gate_evidence
    if _gate_evidence is None:
        script = ROOT / "scripts" / "ci" / "gate_evidence.py"
        spec = importlib.util.spec_from_file_location("gate_evidence", script)
        module = importlib.util.module_from_spec(spec)
        sys.dont_write_bytecode = True
        spec.loader.exec_module(module)
        _gate_evidence = module
    return _gate_evidence


def source(relative: str) -> str | None:
    if relative not in _sources:
        path = ROOT / relative
        _sources[relative] = path.read_text(encoding="utf-8") if path.is_file() else None
    return _sources[relative]


def non_comment(text: str) -> str:
    """Attribute lines only: a commented-out `// #[test]` is not an attribute."""
    kept: list[str] = []
    in_block = False
    for line in text.splitlines():
        stripped = line.strip()
        if in_block:
            if "*/" in stripped:
                in_block = False
            continue
        if stripped.startswith("//"):
            continue
        if stripped.startswith("/*"):
            if "*/" not in stripped:
                in_block = True
            continue
        kept.append(line)
    return "\n".join(kept)


def tag_pattern(tag: str) -> re.Pattern[str]:
    # A longer tag that merely starts with this one (T11-RQ09.10 for T11-RQ09.1) must not match.
    return re.compile(r"@verify=" + re.escape(tag) + r"(?![A-Za-z0-9._:/-])")


def attributes_before(text: str, position: int) -> str:
    """The attribute/comment block directly above an item, comments included even without an attribute."""
    balance = gate_evidence()._bracket_balance
    line_start = text.rfind("\n", 0, position) + 1
    prefix = text[line_start:position]
    collected: list[str] = []
    if prefix.strip():
        collected.append(prefix)
    depth = balance(prefix)
    previous = text[: max(line_start - 1, 0)].splitlines()
    for line in reversed(previous):
        stripped = line.strip()
        if depth > 0:
            collected.append(line)
            depth += balance(line)
            continue
        if not stripped:
            if collected:
                collected.append(line)
            continue
        if stripped.startswith(("//", "/*", "*")) or stripped.endswith("*/"):
            collected.append(line)
            continue
        if stripped.startswith("#["):
            collected.append(line)
            depth += balance(line)
            continue
        break
    return "\n".join(reversed(collected))


def fn_items(text: str, name: str) -> list[dict[str, object]]:
    """Each `fn <name>(` definition with its attached attribute/comment block."""
    module = gate_evidence()
    records: list[dict[str, object]] = []
    for match in re.finditer(r"\bfn\s+" + re.escape(name) + r"\s*\(", text):
        start = module._item_start(text, match.start())
        attrs = attributes_before(text, start)
        code = non_comment(attrs)
        records.append(
            {
                "attrs": attrs,
                "has_test": bool(TEST_ATTR.search(code)),
                "has_ignore": bool(IGNORE_ATTR.search(code)),
            }
        )
    return records


def bound_test_problem(relative: str, name: str, tag: str | None) -> str | None:
    text = source(relative)
    if text is None:
        return f"missing {relative}"
    records = fn_items(text, name)
    if not records:
        return f"{relative} does not define {name}"
    if tag is None:
        if not any(r["has_test"] for r in records):
            return f"{relative}::{name} is not a #[test]/#[tokio::test] fn"
        if not any(r["has_test"] and not r["has_ignore"] for r in records):
            return f"{relative}::{name} is #[ignore]d (an ignored test proves nothing)"
        return None
    labelled = [r for r in records if tag_pattern(tag).search(str(r["attrs"]))]
    if not labelled:
        if tag_pattern(tag).search(text):
            return f"{relative}::{name} does not carry @verify={tag} on the test (the tag is elsewhere in the file)"
        return f"{relative}::{name} carries no @verify={tag}"
    live = [r for r in labelled if r["has_test"] and not r["has_ignore"]]
    if not live:
        if any(r["has_ignore"] for r in labelled):
            return f"{relative}::{name} is #[ignore]d (an ignored test proves nothing)"
        return f"{relative}::{name} carries @verify={tag} but is not a #[test]/#[tokio::test] fn"
    return None


def tag_index() -> dict[str, list[str]]:
    """@verify=<tag> -> repo-relative files in crates/** that carry it."""
    global _tag_index
    if _tag_index is None:
        index: dict[str, list[str]] = {}
        for path in sorted((ROOT / "crates").glob("**/*.rs")):
            text = path.read_text(encoding="utf-8")
            for match in TAG_TOKEN.finditer(text):
                index.setdefault(match.group(1), []).append(
                    path.relative_to(ROOT).as_posix()
                )
        _tag_index = index
    return _tag_index


def doc_carries_scenario(identifier: str) -> bool:
    if not AS_DOC.is_file():
        return False
    lines = AS_DOC.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        if line.strip() != f"@verify={identifier}":
            continue
        for following in lines[index + 1 : index + 4]:
            if following.strip().startswith("Scenario:"):
                return True
    return False


def svc_problems(row: tuple) -> list[str]:
    identifier, relative, name, tag, _description = row
    problems: list[str] = []
    bound = bound_test_problem(relative, name, tag)
    if bound:
        problems.append(f"{identifier} — {bound}")
    if not doc_carries_scenario(identifier):
        problems.append(
            f"{identifier} — {AS_DOC.relative_to(ROOT).as_posix()} carries no "
            f"`@verify={identifier}` line directly before a `Scenario:` line"
        )
    return problems


def req_problems(row: tuple) -> list[str]:
    identifier, prefix, tests, _description = row
    problems: list[str] = []
    index = tag_index()
    for relative, name, tag in tests:
        bound = bound_test_problem(relative, name, tag)
        if bound:
            problems.append(f"{identifier} — {bound}")
    expected = {tag for _relative, _name, tag in tests}
    in_tree = {tag for tag in index if tag.startswith(prefix)}
    expected_prefixed = {tag for tag in expected if tag.startswith(prefix)}
    missing = sorted(expected_prefixed - in_tree)
    unbound = sorted(in_tree - expected_prefixed)
    if missing:
        problems.append(
            f"{identifier} — declared @verify tag(s) are absent from crates/: {', '.join(missing)}"
        )
    if unbound:
        problems.append(
            f"{identifier} — tagged test(s) no scenario binds: {', '.join(unbound)}"
        )
    for tag in sorted(expected):
        files = index.get(tag, [])
        if len(files) != 1:
            problems.append(
                f"{identifier} — @verify={tag} appears {len(files)} time(s) in crates/ "
                f"({', '.join(files) if files else 'nowhere'}); every bound tag must occur once"
            )
    return problems


def main() -> int:
    failures = 0
    matched = 0
    total = 0
    for row in SVC_ROWS:
        identifier, relative, name, _tag, description = row
        refs = {identifier, relative, f"{relative}::{name}"}
        if ONLY and ONLY not in refs:
            continue
        matched += 1
        total += 1
        problems = svc_problems(row)
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}")
            failures += 1
            continue
        print(f"ok {identifier} {description} — {relative}::{name} is a live test and AS-20 declares the scenario")
        print(f"ok: {identifier}")
    for row in REQ_ROWS:
        identifier, _prefix, tests, description = row
        refs = {identifier} | {f"{relative}::{name}" for relative, name, _tag in tests}
        if ONLY and ONLY not in refs:
            continue
        matched += 1
        total += 1
        problems = req_problems(row)
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}")
            failures += 1
            continue
        print(
            f"ok {identifier} {description} — all {len(tests)} bound test(s) defined, "
            "attributed and tagged"
        )
        print(f"ok: {identifier}")
    if ONLY and matched == 0:
        print(f"t11_svc_proof: unknown scenario: {ONLY}", file=sys.stderr)
        return 2
    if failures:
        print(f"t11_svc_proof: FAILED ({failures} scenario(s))", file=sys.stderr)
        return 1
    if ONLY:
        print(f"t11_svc_proof: {ONLY} ok")
    else:
        print(f"t11_svc_proof: all {total} scenarios ok")
    return 0


raise SystemExit(main())
PY
