"""The #1521 certificate's bindings: the waiver mechanism and the certified report.

Three checks, each tagged with the issue's `@verify` id:

- `proof-waiver.1` — the collector's self-test replays a recorded, dated waiver: the unit leaves
  the certified population and the report names it (the self-test's waiver case asserts the table
  row byte-for-byte).
- `proof-waiver.2` — a malformed or unknown-rule waiver fails closed, naming the entry.
- `proof-waiver.3` — the committed 2026-12-08 certified report shows every chunk proven and no
  unwaived failure.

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


if __name__ == "__main__":
    test_the_waiver_self_test_passes()
    test_a_malformed_waiver_fails_closed()
    test_the_certified_report_has_no_unwaived_failure()
    print("proof-waiver tests: 3 passed")
