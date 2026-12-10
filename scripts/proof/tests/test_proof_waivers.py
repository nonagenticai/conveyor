"""The #1521 certificate's bindings: the waiver mechanism and the certified report.

Six checks, each tagged with the issue's `@verify` id:

- `proof-waiver.1` — the collector's self-test replays a recorded, dated waiver: the unit leaves
  the certified population and the report names it (the self-test's waiver case asserts the table
  row byte-for-byte).
- `proof-waiver.2` — a malformed or unknown-rule waiver fails closed, naming the entry.
- `proof-waiver.3` — the committed 2026-12-08 certified report shows every chunk proven and no
  unwaived failure.
- `RENDERKEY.1` — a certificate key binds the waiver set, not only the corpus digest; the second
  test also pins `certify`'s six call keys and both subject ids to the scope, so a reverted wiring
  (corpus digest alone) fails even when `certificate_scope` itself is right.
- `CIBUDGET.1` — the `ciRuns` fact counts `ci` pull_request runs on the PR head only, so `<= 2`
  is the PR-side encoding of the contract's 2 full runs plus one fix run (`docs/plans/
  03-DELIVERY.md` § CI budget).

Run directly (`python3 scripts/proof/tests/test_proof_waivers.py`) or under pytest.
"""

import json
import pathlib
import sys
import tempfile
import uuid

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


def _stub_certify_calls(corpus):
    """Run `certify` against a stub Engine and return its recorded (action, key, payload) calls."""

    class StubEngine:
        calls = []

        def __init__(self, _url, _token):
            pass

        def call(self, action, payload, key):
            StubEngine.calls.append((action, key, payload))
            if action == "proofs.render":
                return {
                    "output": {
                        "lean_source": "theorem unit_ledger_ok : True := by trivial",
                        "facts_sha256": "f" * 64,
                        "model_sha256": corpus["model_sha256"],
                        "spec_sha256": corpus["spec_sha256"],
                    }
                }
            if action == "lean4.check":
                return {"output": {"valid": True, "computation_time_ms": 1}}
            return {
                "output": {
                    "id": str(uuid.uuid4()),
                    "certificate_sha256": "c" * 64,
                    "verdict": "proven",
                }
            }

    run_dir = pathlib.Path(tempfile.mkdtemp())
    (run_dir / "facts").mkdir()
    (run_dir / "units.json").write_text(json.dumps(corpus))
    (run_dir / "facts" / "chunk-000.json").write_text(json.dumps({"kind": "unit_ledger"}))
    (run_dir / "token").write_text("t")

    saved = cu.Engine
    cu.Engine = StubEngine
    try:
        cu.certify(run_dir, "http://stub", run_dir / "token")
    finally:
        cu.Engine = saved
    return StubEngine.calls


def test_certify_keys_bind_the_scope():
    """@verify=RENDERKEY.1 — `certify` derives every key and subject id from the scope, so a
    reverted wiring (corpus digest alone) fails here even though `certificate_scope` is right."""
    corpus = {
        "corpus_sha256": "a" * 64,
        "waiver_sha256": "b" * 64,
        "waivers": [
            {"key": "x/y#1", "rules": ["oneBranch"], "date": "2026-12-09", "reason": "r"}
        ],
        "model_sha256": "m" * 64,
        "spec_sha256": "s" * 64,
        "chunks": [{"name": "chunk-000", "index": 0, "units": 1}],
    }
    scope = cu.sha256_text(corpus["corpus_sha256"] + ":" + corpus["waiver_sha256"])
    calls = _stub_certify_calls(corpus)
    keys = {key for _, key, _ in calls}
    for suffix in ("0:render", "0:check", "0:record",
                   "programme:render", "programme:check", "programme:record"):
        assert f"unit-ledger:{scope}:{suffix}" in keys, suffix
    chunk_record = next(p for _, k, p in calls if k == f"unit-ledger:{scope}:0:record")
    assert chunk_record["idempotency_key"] == f"unit-ledger:{scope}:0:check"
    assert chunk_record["subject_id"] == str(
        uuid.uuid5(uuid.NAMESPACE_OID, f"conveyor-ledger:{scope}:0")
    )
    programme_record = next(
        p for _, k, p in calls if k == f"unit-ledger:{scope}:programme:record"
    )
    assert programme_record["subject_id"] == str(
        uuid.uuid5(uuid.NAMESPACE_OID, f"conveyor-ledger-programme:{scope}")
    )

    plain = {**corpus, "waivers": [], "waiver_sha256": cu.sha256_text("")}
    assert cu.certificate_scope(plain) == plain["corpus_sha256"]
    plain_keys = {key for _, key, _ in _stub_certify_calls(plain)}
    assert f"unit-ledger:{plain['corpus_sha256']}:0:render" in plain_keys


if __name__ == "__main__":
    test_the_waiver_self_test_passes()
    test_a_malformed_waiver_fails_closed()
    test_the_certified_report_has_no_unwaived_failure()
    test_certificate_scope_binds_waivers()
    test_ci_budget_counts_pr_runs_only()
    test_certify_keys_bind_the_scope()
    print("proof-waiver tests: 6 passed")
