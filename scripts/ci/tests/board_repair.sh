#!/usr/bin/env bash
# board_repair.sh — offline fixture matrix for scripts/ci/board_repair.py (#3376 / #3377).
#
# The repair planner is read-only: it computes the exact repairs the live board reports leave to
# a person, never writes to GitHub or a branch, and is idempotent (a repaired board is clean).
# This matrix proves the issue @verify scenarios against fixtures only — no network, no git
# writes, no live GitHub mutation:
#
#   @verify=QLBL.4 open unit without a status label gets the derived status label; labelled unit untouched
#   @verify=QLBL.5 #3255 gains the unit label and #3352 gains unit + status:claimed (and stays clean)
#   QBRD.1 blocked issues gain Blocker: #N from an open blocked-by (or release when closed)
#   QBRD.2 duplicate branches resolve to one branch (open PR head kept / explicit decision)
#   QBRD.3 #626 gets a complete Programme section only with explicit delivery values
#   QBRD.4 idle lanes carry reap/reconfirm decisions and concrete commands; repaired is clean
#   QBRD.5 #3352 issue contract + PR #3358 body repair (or close-pr path); repaired is clean
#
# Usage: bash scripts/ci/tests/board_repair.sh [QLBL.4|QLBL.5|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|QLBL.4|QLBL.5|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5) ;;
  *)
    echo "usage: bash scripts/ci/tests/board_repair.sh [QLBL.4|QLBL.5|QBRD.1|QBRD.2|QBRD.3|QBRD.4|QBRD.5]" >&2
    exit 2
    ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/board-repair.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
import datetime as dt
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(sys.argv[1])
CASE = sys.argv[2]
TMP = pathlib.Path(sys.argv[3])
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import board  # noqa: E402
import board_repair  # noqa: E402
import issue_contract as contract  # noqa: E402

REPO = "nonagenticai/conveyor"
NOW = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)


def at(iso):
    return iso


def ago(hours):
    return (NOW - dt.timedelta(hours=hours)).strftime("%Y-%m-%dT%H:%M:%SZ")


def write(name, data):
    path = TMP / f"{CASE}-{name}.json"
    path.write_text(json.dumps(data), encoding="utf-8")
    return path


def run(fixture, decisions=None):
    cmd = [sys.executable, "-I", str(ROOT / "scripts/ci/board_repair.py"),
           "--fixture", str(write("fixture", fixture)), "--json"]
    if decisions is not None:
        cmd += ["--decisions", str(write("decisions", decisions))]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode not in (0, 1):
        raise AssertionError(f"board_repair exited {proc.returncode}: {proc.stderr}")
    plan = json.loads(proc.stdout)
    assert proc.returncode == (1 if (plan["repairs"] or plan["decisions"]) else 0), proc.stdout
    return proc.returncode, plan


def find_repairs(plan, kind, issue=None):
    return [r for r in plan["repairs"]
            if r["kind"] == kind and (issue is None or r.get("issue") == issue)]


def find_decisions(plan, kind=None, issue=None):
    return [d for d in plan["decisions"]
            if (kind is None or d["kind"] == kind)
            and (issue is None or d.get("issue") == issue)]


LEGACY_3352_BODY = """## BDD User Story

**As a** conveyor maintainer
**I want** the three test harnesses to parse under bash 3.2.57
**So that** they run on macOS system bash and in CI without bash 4+

## Acceptance Criteria

### Scenario: t12_acceptance_closure.sh parses under bash 3.2
**Given** the file `scripts/ci/tests/t12_acceptance_closure.sh`
**When** I run `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh`
**Then** the command exits with status 0 and produces no parse errors
**@verify=BASH32-T12-PARSE**
"""

REPAIRED_3352_BODY = """## Goal
Make the three test harnesses parse under bash 3.2.57.

## Programme

| Field | Value |
|---|---|
| Tranche | 0 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — the harnesses parse under bash 3.2 |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Issue | #3352 | main@fb79df18003abbf387153a0df999ce1303783c61 |

## Baseline
- Code: `main@fb79df18003abbf387153a0df999ce1303783c61`, measured 2026-12-22.

## User story
As a conveyor maintainer, I want the three test harnesses to parse under bash 3.2.57, so that they run on macOS system bash and in CI without bash 4+.

## Parts and acceptance criteria

### P1 — t12_acceptance_closure.sh parses under bash 3.2
@verify=BASH32-T12-PARSE
Scenario: t12_acceptance_closure.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t12_acceptance_closure.sh`
  When `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T12-PARSE`

### P2 — t0_record_manifests.sh parses under bash 3.2
@verify=BASH32-T0-PARSE
Scenario: t0_record_manifests.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t0_record_manifests.sh`
  When `/bin/bash -n scripts/ci/tests/t0_record_manifests.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T0-PARSE`

### P3 — t20_record_reconcile.sh parses under bash 3.2
@verify=BASH32-T20-PARSE
Scenario: t20_record_reconcile.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t20_record_reconcile.sh`
  When `/bin/bash -n scripts/ci/tests/t20_record_reconcile.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T20-PARSE`

### P4 — the fixed harnesses still execute
@verify=BASH32-RUNTIME
Scenario: the fixed harnesses still execute
  Given the three fixed test harnesses
  When each test script runs on the test data
  Then each exits 0 and produces the expected results
Verify: `bash scripts/ci/tests/board.sh BASH32-RUNTIME`

## Dependencies

| Relation | Issue | Why | State |
|---|---|---|---|
| related | #3352 | this unit | open |

## Definition of ready

- [x] **Independent** — three test harness files; no blocked-by on another unit.
- [x] **Negotiable** — the heredoc-to-variable pattern is fixed; edit placement is settled at delivery.
- [x] **Valuable** — removes the bash 3.2 parse failure measured on macOS system bash.
- [x] **Estimable** — three scripts listed with baseline main@fb79df18003abbf387153a0df999ce1303783c61.
- [x] **Small** — three test harnesses, one branch and one PR for #3352.
- [x] **Testable** — BASH32-T12-PARSE runs `/bin/bash -n` in the fixture matrix.

## Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| BASH32-T12-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T12-PARSE` |
| BASH32-T0-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T0-PARSE` |
| BASH32-T20-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T20-PARSE` |
| BASH32-RUNTIME | to fill | `bash scripts/ci/tests/board.sh BASH32-RUNTIME` |
"""

PR_3358_BODY = """Closes #3352

## User story
As a conveyor maintainer, I want the three test harnesses to parse under bash 3.2.57, so that they run on macOS system bash and in CI without bash 4+.

## Parts and acceptance criteria

### P1 — t12_acceptance_closure.sh parses under bash 3.2
@verify=BASH32-T12-PARSE
Scenario: t12_acceptance_closure.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t12_acceptance_closure.sh`
  When `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T12-PARSE`

### P2 — t0_record_manifests.sh parses under bash 3.2
@verify=BASH32-T0-PARSE
Scenario: t0_record_manifests.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t0_record_manifests.sh`
  When `/bin/bash -n scripts/ci/tests/t0_record_manifests.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T0-PARSE`

### P3 — t20_record_reconcile.sh parses under bash 3.2
@verify=BASH32-T20-PARSE
Scenario: t20_record_reconcile.sh parses under bash 3.2
  Given the file `scripts/ci/tests/t20_record_reconcile.sh`
  When `/bin/bash -n scripts/ci/tests/t20_record_reconcile.sh` runs
  Then it exits 0 with no parse errors
Verify: `bash scripts/ci/tests/board.sh BASH32-T20-PARSE`

### P4 — the fixed harnesses still execute
@verify=BASH32-RUNTIME
Scenario: the fixed harnesses still execute
  Given the three fixed test harnesses
  When each test script runs on the test data
  Then each exits 0 and produces the expected results
Verify: `bash scripts/ci/tests/board.sh BASH32-RUNTIME`

## Definition of ready

- [x] **Independent** — three test harness files; no blocked-by on another unit.
- [x] **Negotiable** — the heredoc-to-variable pattern is fixed; edit placement is settled at delivery.
- [x] **Valuable** — removes the bash 3.2 parse failure measured on macOS system bash.
- [x] **Estimable** — three scripts listed with baseline main@fb79df18003abbf387153a0df999ce1303783c61.
- [x] **Small** — three test harnesses, one branch and one PR for #3352.
- [x] **Testable** — BASH32-T12-PARSE runs `/bin/bash -n` in the fixture matrix.

## Definition of done

| Scenario | Evidence | Verify |
|---|---|---|
| BASH32-T12-PARSE | `bash scripts/ci/tests/board.sh BASH32-T12-PARSE` passed exit 0 at 147a6f3541 | `bash scripts/ci/tests/board.sh BASH32-T12-PARSE` |
| BASH32-T0-PARSE | `bash scripts/ci/tests/board.sh BASH32-T0-PARSE` passed exit 0 at 147a6f3541 | `bash scripts/ci/tests/board.sh BASH32-T0-PARSE` |
| BASH32-T20-PARSE | `bash scripts/ci/tests/board.sh BASH32-T20-PARSE` passed exit 0 at 147a6f3541 | `bash scripts/ci/tests/board.sh BASH32-T20-PARSE` |
| BASH32-RUNTIME | `bash scripts/ci/tests/board.sh BASH32-RUNTIME` passed exit 0 at 147a6f3541 | `bash scripts/ci/tests/board.sh BASH32-RUNTIME` |
"""


def issue(number, title, labels, body="", created="2026-11-01T00:00:00Z", updated=None):
    return {
        "number": number,
        "title": title,
        "labels": list(labels),
        "body": body,
        "created_at": created,
        "updated_at": updated or ago(1),
    }


def blocked_body(dep, claim=False):
    text = (
        "## Goal\n\nA blocked unit.\n\n"
        "## Dependencies\n\n"
        "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        f"| blocked-by | #{dep} | waits on it | open |\n"
    )
    if claim:
        text += (
            "\n## Claim\n\n| Field | Value |\n|---|---|\n"
            "| Branch | `issue/3301-old` |\n| HEAD | `abc1234` |\n"
            "| Session | m4/old |\n| Updated | 2026-12-01 |\n| Adopted-from | — |\n"
        )
    return text


def check_qlbl4():
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(998, "unit with no status label", ["unit"]),
            issue(999, "ready unit", ["unit", "status:ready"]),
        ],
        "prs": [], "branches": [], "blocker_states": {},
    }
    rc, plan = run(fixture, {"labels": {"998": {"status": "status:ready"}}})
    assert rc == 1
    repairs = find_repairs(plan, "label", 998)
    assert len(repairs) == 1, repairs
    assert repairs[0]["action"] == "add-label", repairs[0]
    assert repairs[0]["labels_add"] == ["status:ready"], repairs[0]
    assert repairs[0]["labels_remove"] == [], repairs[0]
    assert "--add-label status:ready" in repairs[0]["commands"][0], repairs[0]
    assert not find_repairs(plan, "label", 999), "a ready unit must not be reported or repaired"
    assert not plan["decisions"], plan["decisions"]
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(998, "unit with no status label", ["unit", "status:ready"]),
            issue(999, "ready unit", ["unit", "status:ready"]),
        ],
        "prs": [], "branches": [], "blocker_states": {},
    }
    rc2, plan2 = run(repaired)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


def check_qlbl5():
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(3255, "docs: queue-operations codeql row", ["status:claimed"]),
            issue(3352, "Fix bash 3.2 parse failures", [], LEGACY_3352_BODY,
                  created="2026-12-22T07:16:31Z", updated="2026-12-22T08:00:00Z"),
        ],
        "prs": [{
            "number": 3358, "head": "issue/3352-bash32-clean", "closes": [3352],
            "body": "Closes #3352\n", "head_sha": "147a6f3541",
            "updated_at": "2026-12-22T08:00:00Z",
        }],
        "branches": ["issue/3352-bash32-clean"],
        "blocker_states": {},
        "decisions": {
            "issues": {"3352": {"body": REPAIRED_3352_BODY}},
            "prs": {"3358": {"body": PR_3358_BODY, "head_sha": "147a6f3541"}},
        },
    }
    rc, plan = run(fixture)
    assert rc == 1
    r3255 = find_repairs(plan, "label", 3255)
    assert len(r3255) == 1 and r3255[0]["labels_add"] == ["unit"], r3255
    assert r3255[0]["labels_remove"] == [], r3255
    assert "--add-label unit" in r3255[0]["commands"][0], r3255
    r3352 = find_repairs(plan, "label", 3352)
    assert len(r3352) == 1, r3352
    assert set(r3352[0]["labels_add"]) == {"unit", "status:claimed"}, r3352
    cmd = r3352[0]["commands"][0]
    assert "--add-label unit" in cmd and "--add-label status:claimed" in cmd, cmd
    ic = find_repairs(plan, "issue-contract", 3352)
    assert len(ic) == 1 and ic[0]["body_after"] == REPAIRED_3352_BODY, ic
    prr = [r for r in find_repairs(plan, "pr-contract", 3352) if r.get("pr") == 3358]
    assert len(prr) == 1 and prr[0]["body_after"] == PR_3358_BODY, prr
    assert not prr[0].get("requires_decision"), prr
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(3255, "docs: queue-operations codeql row", ["unit", "status:claimed"]),
            issue(3352, "Fix bash 3.2 parse failures", ["unit", "status:claimed"],
                  REPAIRED_3352_BODY, created="2026-12-22T07:16:31Z",
                  updated="2026-12-22T08:00:00Z"),
        ],
        "prs": [{
            "number": 3358, "head": "issue/3352-bash32-clean", "closes": [3352],
            "body": PR_3358_BODY, "head_sha": "147a6f3541",
            "updated_at": "2026-12-22T08:00:00Z",
        }],
        "branches": ["issue/3352-bash32-clean"],
        "blocker_states": {},
    }
    rc2, plan2 = run(repaired)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


def check_qbrd1():
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(3299, "[ARCH] Refactor compliance review A", ["unit", "status:blocked"],
                  blocked_body(3146)),
            issue(3300, "[ARCH] Refactor compliance review B", ["unit", "status:blocked"],
                  blocked_body(3146)),
            issue(3301, "[ARCH] Refactor compliance review C", ["unit", "status:blocked"],
                  blocked_body(999, claim=True)),
        ],
        "prs": [], "branches": [],
        "blocker_states": {"3146": "open", "999": "closed"},
    }
    rc, plan = run(fixture)
    assert rc == 1
    repaired_raw = []
    for number in (3299, 3300):
        repairs = find_repairs(plan, "blocker", number)
        assert len(repairs) == 1, repairs
        repair = repairs[0]
        assert repair["action"] == "insert-blocker", repair
        assert repair["add_line"] == "Blocker: #3146", repair
        assert board.blockers_of(repair["body_after"]) == [3146], repair["body_after"]
        repaired_raw.append(issue(number, f"issue {number}", ["unit", "status:blocked"],
                                  repair["body_after"]))
    release = find_repairs(plan, "blocker", 3301)
    assert len(release) == 1, release
    assert release[0]["action"] == "release-block", release[0]
    assert release[0]["labels_remove"] == ["status:blocked"], release[0]
    assert release[0]["labels_add"] == ["status:ready"], release[0]
    assert "issue/3301-old" not in release[0]["body_after"], release[0]["body_after"]
    repaired_raw.append(issue(3301, "issue 3301", ["unit", "status:ready"],
                              release[0]["body_after"]))
    assert not plan["decisions"], plan["decisions"]
    # board.py must report no Rule B for the repaired bodies.
    repaired_parsed = [board_repair._fixture_issue(raw, NOW) for raw in repaired_raw]
    state = lambda n: "open" if n == 3146 else "closed"
    _fixes, reports = board.plan(repaired_parsed, [], [], state, NOW)
    assert not [r for r in reports if r["rule"] == "B"], reports
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": repaired_raw, "prs": [], "branches": [],
        "blocker_states": {"3146": "open", "999": "closed"},
    }
    rc2, plan2 = run(repaired)
    assert rc2 == 0 and plan2["repairs"] == [] and plan2["decisions"] == [], plan2


def check_qbrd2():
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(2441, "connections: TENANT-PROVISIONING", ["unit", "status:claimed"]),
            issue(3352, "Fix bash 3.2 parse failures", ["unit", "status:claimed"],
                  REPAIRED_3352_BODY, created="2026-12-22T07:16:31Z",
                  updated="2026-12-22T08:00:00Z"),
        ],
        "prs": [{
            "number": 3358, "head": "issue/3352-bash32-clean", "closes": [],
            "body": "chore: bash32 harness fix\n", "updated_at": "2026-12-22T08:00:00Z",
        }],
        "branches": [
            "issue/2441-batch-ten", "issue/2441-tenant-provisioning",
            "issue/3352-bash32-clean", "issue/3352-bash32-test-fixes",
        ],
        "blocker_states": {},
        "branch_unique_commits": {
            "issue/2441-batch-ten": 0, "issue/2441-tenant-provisioning": 0,
            "issue/3352-bash32-clean": 0, "issue/3352-bash32-test-fixes": 0,
        },
    }
    rc, plan = run(fixture)
    assert rc == 1
    d2441 = find_decisions(plan, "branch", 2441)
    assert len(d2441) == 1, plan["decisions"]
    opts = d2441[0]["options"]
    assert "issue/2441-batch-ten" in opts and "issue/2441-tenant-provisioning" in opts, opts
    b3352 = find_repairs(plan, "branch", 3352)
    assert len(b3352) == 1, b3352
    assert b3352[0]["action"] == "delete-branch", b3352[0]
    assert b3352[0]["branch"] == "issue/3352-bash32-test-fixes", b3352[0]
    assert b3352[0]["keep"] == "issue/3352-bash32-clean", b3352[0]
    assert b3352[0]["commands"] == [
        "git push origin --delete issue/3352-bash32-test-fixes"
    ], b3352[0]["commands"]
    rc2, plan2 = run(fixture, {"branches": {"2441": {"keep": "issue/2441-batch-ten"}}})
    assert rc2 == 1
    assert not find_decisions(plan2, "branch", 2441)
    b2441 = find_repairs(plan2, "branch", 2441)
    assert len(b2441) == 1 and b2441[0]["branch"] == "issue/2441-tenant-provisioning", b2441
    assert b2441[0]["keep"] == "issue/2441-batch-ten", b2441[0]
    assert b2441[0]["commands"] == [
        "git push origin --delete issue/2441-tenant-provisioning"
    ], b2441[0]["commands"]
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": fixture["issues"],
        "prs": fixture["prs"],
        "branches": ["issue/2441-batch-ten", "issue/3352-bash32-clean"],
        "blocker_states": {},
    }
    rc3, plan3 = run(repaired)
    assert rc3 == 0 and plan3["repairs"] == [] and plan3["decisions"] == [], plan3


def check_qbrd3():
    body = (
        "## Goal\n\nFix the router.\n\n"
        "## Plan/audit source\n\nFound by probes; plan `docs/plans/slices/S13-n8n-engine.md`.\n\n"
        "## References\n\n| kind | reference | resolves at |\n|---|---|---|\n"
        "| plan | `docs/plans/slices/S13-n8n-engine.md` | main@29cc3820 |\n"
    )
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(626, "fix: the router refuses unknown models", ["unit", "S13", "status:not-ready"],
                  body, created="2026-11-23T00:00:00Z"),
        ],
        "prs": [], "branches": [], "blocker_states": {},
    }
    rc, plan = run(fixture)
    assert rc == 1
    assert not find_repairs(plan, "programme", 626), "no Programme may be invented without values"
    decisions = find_decisions(plan, "programme", 626)
    assert len(decisions) == 1, plan["decisions"]
    assert "Tranche" in decisions[0]["question"], decisions[0]
    assert "ADM phase/plateau" in decisions[0]["question"], decisions[0]
    assert "Benefits" in decisions[0]["question"], decisions[0]
    values = {
        "tranche": "0",
        "brief": "docs/plans/slices/S13-n8n-engine.md",
        "adm": "none (no architecture change)",
        "benefits": "enabling — the router honours its contract",
    }
    rc2, plan2 = run(fixture, {"programme": {"626": values}})
    assert rc2 == 1
    repairs = find_repairs(plan2, "programme", 626)
    assert len(repairs) == 1, repairs
    repair = repairs[0]
    assert repair["action"] == "add-programme", repair
    for field in contract.PROGRAMME_FIELDS:
        assert field in repair["values"], (field, repair["values"])
    assert board.programme_gaps(repair["body_after"], strict_values=True) == [], repair["body_after"]
    assert "## Programme" in repair["body_after"], repair["body_after"]
    assert repair["commands"] == ["gh issue edit 626 --repo nonagenticai/conveyor --body-file -"], repair
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(626, "fix: the router refuses unknown models", ["unit", "S13", "status:not-ready"],
                  repair["body_after"], created="2026-11-23T00:00:00Z"),
        ],
        "prs": [], "branches": [], "blocker_states": {},
    }
    rc3, plan3 = run(repaired)
    assert rc3 == 0 and plan3["repairs"] == [] and plan3["decisions"] == [], plan3


def check_qbrd4():
    lanes = [(1923, 118), (2441, 121), (2679, 41), (3122, 37)]
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(n, f"lane {n}", ["unit", "status:claimed"], updated=ago(h))
            for n, h in lanes
        ],
        "prs": [],
        "branches": [f"issue/{n}-work" for n, _h in lanes],
        "blocker_states": {},
    }
    rc, plan = run(fixture)
    assert rc == 1
    assert not find_repairs(plan, "idle-lane"), "idle lanes need an explicit decision"
    for n, h in lanes:
        decisions = find_decisions(plan, "idle-lane", n)
        assert len(decisions) == 1, (n, plan["decisions"])
        item = decisions[0]
        assert item["hours"] == h, (n, item)
        expected_ladder = "48 h: adoptable" if h >= 48 else "24 h: reaper candidate"
        assert item["ladder"] == expected_ladder, (n, item)
        actions = [o["action"] for o in item["options"]]
        assert actions == ["reconfirm", "reap"], item
        reap = item["options"][1]["commands"]
        assert any(f"git push origin --delete issue/{n}-work" in c for c in reap), reap
        assert any(f"gh issue comment {n}" in c for c in reap), reap
    decisions_in = {
        "idle": {
            "1923": {"action": "reconfirm", "note": "owner confirmed active"},
            "2441": {"action": "reap", "note": "superseded by the new lane"},
            "2679": {"action": "reconfirm", "note": "resumed after review"},
            "3122": {"action": "reap", "note": "stalled; handoff recorded"},
        }
    }
    rc2, plan2 = run(fixture, decisions_in)
    assert rc2 == 1
    for n in (1923, 2679):
        repairs = find_repairs(plan2, "idle-lane", n)
        assert len(repairs) == 1 and repairs[0]["action"] == "reconfirm-lane", repairs
        cmd = repairs[0]["commands"][0]
        assert "2026-12-22" in cmd and f"gh issue comment {n}" in cmd, cmd
    for n in (2441, 3122):
        repairs = find_repairs(plan2, "idle-lane", n)
        assert len(repairs) == 1 and repairs[0]["action"] == "reap-lane", repairs
        cmds = repairs[0]["commands"]
        assert any("handoff" in c for c in cmds), cmds
        assert any(f"git push origin --delete issue/{n}-work" in c for c in cmds), cmds
    assert not find_decisions(plan2, "idle-lane"), plan2["decisions"]
    repaired = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(n, f"lane {n}", ["unit", "status:claimed"], updated=ago(1))
            for n, _h in lanes
        ],
        "prs": [],
        "branches": ["issue/1923-work", "issue/2679-work"],
        "blocker_states": {},
    }
    rc3, plan3 = run(repaired)
    assert rc3 == 0 and plan3["repairs"] == [] and plan3["decisions"] == [], plan3


def check_qbrd5():
    fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [
            issue(3352, "Fix bash 3.2 parse failures", ["unit", "status:claimed"],
                  LEGACY_3352_BODY, created="2026-12-22T07:16:31Z",
                  updated="2026-12-22T08:00:00Z"),
        ],
        "prs": [{
            "number": 3358, "head": "issue/3352-bash32-clean", "closes": [3352],
            "body": "Closes #3352\n", "head_sha": "147a6f3541",
            "updated_at": "2026-12-22T08:00:00Z",
        }],
        "branches": ["issue/3352-bash32-clean"],
        "blocker_states": {},
    }
    rc, plan = run(fixture)
    assert rc == 1
    ic_dec = find_decisions(plan, "issue-contract", 3352)
    assert len(ic_dec) == 1, plan["decisions"]
    assert "Goal" in ic_dec[0]["question"] and "Programme" in ic_dec[0]["question"], ic_dec[0]
    pr_dec = find_decisions(plan, "pr-contract", 3358)
    assert len(pr_dec) == 1, plan["decisions"]
    assert not [r for r in find_repairs(plan, "issue-contract", 3352)
                if not r.get("requires_decision")], "issue body cannot be invented"
    decisions_in = {
        "issues": {"3352": {"body": REPAIRED_3352_BODY}},
        "prs": {"3358": {"body": PR_3358_BODY, "head_sha": "147a6f3541"}},
    }
    rc2, plan2 = run(fixture, decisions_in)
    assert rc2 == 1
    ic = find_repairs(plan2, "issue-contract", 3352)
    assert len(ic) == 1 and ic[0]["body_after"] == REPAIRED_3352_BODY, ic
    pr = [r for r in find_repairs(plan2, "pr-contract", 3352) if r.get("pr") == 3358]
    assert len(pr) == 1, pr
    assert pr[0]["action"] == "replace-pr-body", pr[0]
    assert pr[0]["body_after"] == PR_3358_BODY, pr[0]
    assert not pr[0].get("requires_decision") and "remaining_gaps" not in pr[0], pr[0]
    assert pr[0]["commands"] == [
        "gh pr edit 3358 --repo nonagenticai/conveyor --body-file -"
    ], pr[0]["commands"]
    assert not plan2["decisions"], plan2["decisions"]
    repaired_issue = board_repair._fixture_issue(
        issue(3352, "Fix bash 3.2 parse failures", ["unit", "status:claimed"],
              REPAIRED_3352_BODY, created="2026-12-22T07:16:31Z",
              updated="2026-12-22T08:00:00Z"), NOW)
    assert board.pr_contract_issue_gaps(repaired_issue) == []
    assert board_repair._pr_structural_gaps(
        PR_3358_BODY, REPAIRED_3352_BODY, ("147a6f3541",)
    ) == []
    assert contract.contract_gaps(
        REPAIRED_3352_BODY, require_invest=True, require_story=True,
        require_routes=True, require_produced_gates=True, strict_programme_values=True,
    ) == []
    # The alternative documented path: close PR #3358 and keep one branch path.
    close_decisions = {
        "issues": {"3352": {"body": REPAIRED_3352_BODY}},
        "prs": {"3358": {
            "action": "close",
            "note": "single path kept: issue/3352-bash32-clean; PR #3358 closed; issue #3352 repaired",
        }},
    }
    rc3, plan3 = run(fixture, close_decisions)
    assert rc3 == 1
    closed = [r for r in find_repairs(plan3, "pr-contract", 3352) if r.get("action") == "close-pr"]
    assert len(closed) == 1, plan3["repairs"]
    assert closed[0]["commands"][0].startswith(
        "gh pr close 3358 --repo nonagenticai/conveyor --comment "
    ), closed[0]["commands"]
    repaired_raw_issue = issue(
        3352, "Fix bash 3.2 parse failures", ["unit", "status:claimed"],
        REPAIRED_3352_BODY, created="2026-12-22T07:16:31Z",
        updated="2026-12-22T08:00:00Z")
    repaired_fixture = {
        "repo": REPO, "now": NOW.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "issues": [repaired_raw_issue],
        "prs": [{
            "number": 3358, "head": "issue/3352-bash32-clean", "closes": [3352],
            "body": PR_3358_BODY, "head_sha": "147a6f3541",
            "updated_at": "2026-12-22T08:00:00Z",
        }],
        "branches": ["issue/3352-bash32-clean"],
        "blocker_states": {},
    }
    rc4, plan4 = run(repaired_fixture)
    assert rc4 == 0 and plan4["repairs"] == [] and plan4["decisions"] == [], plan4
    # The live PR read carries the body AND the head SHA in one call: without the head SHA
    # every DoD row was reported as missing the head and every open PR got a false repair.
    import os
    bindir = TMP / "bin"
    bindir.mkdir(exist_ok=True)
    stub = bindir / "gh"
    stub.write_text(
        "#!/bin/sh\n"
        "case \"$*\" in\n"
        "  *body,headRefOid*) printf '%s' '{\"body\": \"Closes #3352\\n\", \"headRefOid\": \"abc123def456\"}' ;;\n"
        "  *) exit 1 ;;\n"
        "esac\n"
    )
    stub.chmod(0o755)
    old_path = os.environ.get("PATH", "")
    os.environ["PATH"] = f"{bindir}:{old_path}"
    try:
        live_body, live_head = board_repair._live_pr(REPO, 3358)
    finally:
        os.environ["PATH"] = old_path
    assert live_body.startswith("Closes #3352") and live_head == "abc123def456", (
        live_body, live_head)


CASES = {
    "QLBL.4": check_qlbl4,
    "QLBL.5": check_qlbl5,
    "QBRD.1": check_qbrd1,
    "QBRD.2": check_qbrd2,
    "QBRD.3": check_qbrd3,
    "QBRD.4": check_qbrd4,
    "QBRD.5": check_qbrd5,
}

if CASE == "all":
    for name, fn in CASES.items():
        fn()
        print(f"case {name} ok")
else:
    CASES[CASE]()
    print(f"case {CASE} ok")
PY

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
fail=0

# @verify=QLBL.4
if wants QLBL.4; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QLBL.4 "$TMP" 2>&1); then
    ok "QLBL.4 an unlabelled open unit gets its derived status label by number and a ready unit is left untouched; repaired board is clean"
  else
    bad "QLBL.4 $out"
  fi
fi

# @verify=QLBL.5
if wants QLBL.5; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QLBL.5 "$TMP" 2>&1); then
    ok "QLBL.5 #3255 gains unit and #3352 gains unit+status:claimed with its contract and PR body repaired; repaired board is clean"
  else
    bad "QLBL.5 $out"
  fi
fi

# QBRD.1
if wants QBRD.1; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QBRD.1 "$TMP" 2>&1); then
    ok "QBRD.1 blocked issues insert Blocker: #3146 from the open Dependencies row, closed blockers release, and repaired bodies clear Rule B"
  else
    bad "QBRD.1 $out"
  fi
fi

# QBRD.2
if wants QBRD.2; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QBRD.2 "$TMP" 2>&1); then
    ok "QBRD.2 duplicate branches #2441/#3352 resolve to one branch (PR head kept, explicit decision honoured, delete command exact); repaired board is clean"
  else
    bad "QBRD.2 $out"
  fi
fi

# QBRD.3
if wants QBRD.3; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QBRD.3 "$TMP" 2>&1); then
    ok "QBRD.3 #626 Programme fields are never invented; explicit values produce a complete Programme section that clears the P gaps; repaired board is clean"
  else
    bad "QBRD.3 $out"
  fi
fi

# QBRD.4
if wants QBRD.4; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QBRD.4 "$TMP" 2>&1); then
    ok "QBRD.4 idle lanes #1923/#2441/#2679/#3122 carry exact ladder states, reap/reconfirm options, dated commands on decision, and no idle lane after repair"
  else
    bad "QBRD.4 $out"
  fi
fi

# QBRD.5
if wants QBRD.5; then
  if out=$(python3 -I "$TMP/check.py" "$ROOT" QBRD.5 "$TMP" 2>&1); then
    ok "QBRD.5 #3352 contract body and PR #3358 body repair pass the contract (or close-pr path); repaired board is clean"
  else
    bad "QBRD.5 $out"
  fi
fi

exit "$fail"
