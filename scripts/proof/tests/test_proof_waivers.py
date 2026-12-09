"""The #1521 certificate's bindings: the waiver mechanism and the certified report.

Five checks, each tagged with the issue's `@verify` id:

- `proof-waiver.1` — the collector's self-test replays a recorded, dated waiver: the unit leaves
  the certified population and the report names it (the self-test's waiver case asserts the table
  row byte-for-byte).
- `proof-waiver.2` — a malformed or unknown-rule waiver fails closed, naming the entry.
- `proof-waiver.3` — the committed 2026-12-08 certified report shows every chunk proven and no
  unwaived failure.
- `RENDERKEY.1` — a certificate key binds the waiver set, not only the corpus digest.
- `CIBUDGET.1` — the `ciRuns` fact counts `ci` pull_request runs on the PR head only, so `<= 2`
  is the PR-side encoding of the contract's 2 full runs plus one fix run (`docs/plans/
  03-DELIVERY.md` § CI budget).

Run directly (`python3 scripts/proof/tests/test_proof_waivers.py`) or under pytest.
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "proof"))

import collect_units as cu  # noqa: E402

CERTIFIED = ROOT / "docs" / "evidence" / "units" / "2026-12-08-certified"


def test_the_waiver_self_test_passes():
    """@verify=proof-waiver.1 — a recorded waiver excludes the unit and the report names it."""
    assert cu.self_test() == 0


def test_a_malformed_waiver_fails_closed():
    """@verify=proof-waiver.2 — a waiver with no rule, date or reason (or an unknown rule) exits."""
    for bad, needle in (
        ({"waived": {"x/y#3": {"date": "2026-12-04", "reason": "r"}}}, "names no rule"),
        ({"waived": {"x/y#3": {"rules": ["nope"], "date": "2026-12-04", "reason": "r"}}},
         "unknown rule"),
        ({"waived": {"x/y#3": {"rules": ["verifyParts"], "reason": "r"}}}, "no ISO date"),
        ({"waived": {"x/y#3": {"rules": ["verifyParts"], "date": "2026-12-04"}}}, "no reason"),
    ):
        try:
            cu.parse_waivers(bad)
        except SystemExit as error:
            assert needle in str(error), str(error)
        else:
            raise AssertionError(f"expected SystemExit naming {needle!r}")


def test_the_certified_report_has_no_unwaived_failure():
    """@verify=proof-waiver.3 — the committed report proves every chunk and names every waiver."""
    report = (CERTIFIED / "report.md").read_text()
    certificates = json.loads((CERTIFIED / "certificates.json").read_text())
    chunks = {row["name"]: row for row in certificates["chunks"]}
    assert sorted(chunks) == ["chunk-000", "chunk-001", "chunk-002", "chunk-003"], sorted(chunks)
    for name, row in chunks.items():
        assert row["valid"] is True, (name, row)
        assert row["verdict"] == "proven", (name, row)
        assert f"| `{name}` |" in report and "proven" in report, name
    assert "**0 completed unit(s) fail the model unwaived.**" in report
    waivers = json.loads((ROOT / "scripts" / "proof" / "adopted.json").read_text())["waived"]
    for key in waivers:
        assert f"| `{key}` |" in report, key
    assert certificates["programme"]["verdict"] == "proven", certificates["programme"]


def _scoped_corpus(waivers):
    """A minimal `apply_waivers` input: two units, each failing one rule the waiver names."""
    corpus = {
        "corpus_sha256": cu.sha256_text("the unit corpus"),
        "counts": {},
        "units": [
            {
                "key": "x/y#1",
                "rules": {"oneBranch": False, "verifyParts": True},
                "failed_rules": ["oneBranch"],
                "facts": {},
            },
            {
                "key": "x/y#2",
                "rules": {"oneBranch": True, "verifyParts": False},
                "failed_rules": ["verifyParts"],
                "facts": {},
            },
        ],
    }
    return cu.apply_waivers(corpus, waivers)


def test_certificate_scope_binds_waivers():
    """@verify=RENDERKEY.1 — a certificate key binds the waiver set as well as the corpus."""
    no_waivers = {"corpus_sha256": cu.sha256_text("the unit corpus")}
    assert cu.certificate_scope(no_waivers) == no_waivers["corpus_sha256"]

    empty = _scoped_corpus({})
    assert empty["waivers"] == []
    assert cu.certificate_scope(empty) == empty["corpus_sha256"]

    waiver_one = cu.parse_waivers(
        {"waived": {"x/y#1": {"rules": ["oneBranch"], "date": "2026-12-09", "reason": "one"}}}
    )
    waiver_two = cu.parse_waivers(
        {"waived": {"x/y#2": {"rules": ["verifyParts"], "date": "2026-12-09", "reason": "two"}}}
    )
    first = _scoped_corpus(waiver_one)
    second = _scoped_corpus(waiver_two)
    assert first["corpus_sha256"] == second["corpus_sha256"]
    assert cu.certificate_scope(first) != cu.certificate_scope(second)
    assert cu.certificate_scope(first) != first["corpus_sha256"]
    assert cu.certificate_scope(first) == cu.sha256_text(
        first["corpus_sha256"] + ":" + first["waiver_sha256"]
    )
    again = _scoped_corpus(waiver_one)
    assert cu.certificate_scope(again) == cu.certificate_scope(first)


def test_ci_budget_counts_pr_runs_only():
    """@verify=CIBUDGET.1 — only `ci` pull_request runs on the PR head count; the merge-group
    and push events never do, and `<= 2` is the PR run plus one fix run, not a loosened bound."""
    sha = "s1"

    def budget(runs):
        facts = {
            "issue": "closed",
            "pull": "merged",
            "branchDeleted": True,
            "branches": 1,
            "pulls": 1,
            "ciRuns": cu.count_ci_runs(runs, sha),
            "closesKeyword": True,
            "verifyParts": True,
            "story": True,
            "unit": True,
        }
        return facts["ciRuns"], cu.local_rules(facts)["ciBudget"]

    mixed = {
        sha: [
            {"name": "ci", "event": "pull_request", "conclusion": "success"},
            {"name": "ci", "event": "merge_group", "conclusion": "success"},
            {"name": "ci", "event": "push", "conclusion": "success"},
        ]
    }
    assert budget(mixed) == (1, True), "only the pull_request run counts"

    one_fix = {
        sha: [*mixed[sha], {"name": "ci", "event": "pull_request", "conclusion": "failure"}]
    }
    assert budget(one_fix) == (2, True), "the PR run plus one fix run is within budget"

    two_fixes = {
        sha: [*one_fix[sha], {"name": "ci", "event": "pull_request", "conclusion": "success"}]
    }
    assert budget(two_fixes) == (3, False), "a second fix run exceeds the PR-side budget"

    assert cu.count_ci_runs(
        {sha: [{"name": "ci", "event": "merge_group"}, {"name": "ci", "event": "push"}]}, sha
    ) == 0, "merge-group and push runs never count"
    assert cu.count_ci_runs({"s2": mixed[sha]}, sha) is None, "an unseen sha is unknown, not zero"


if __name__ == "__main__":
    test_the_waiver_self_test_passes()
    test_a_malformed_waiver_fails_closed()
    test_the_certified_report_has_no_unwaived_failure()
    test_certificate_scope_binds_waivers()
    test_ci_budget_counts_pr_runs_only()
    print("proof-waiver tests: 5 passed")
