#!/usr/bin/env bash
# record_truth_refresh.sh — T18 plan status and signed-in walk evidence truth refresh (#3331).
#
# @verify=RECORDTRUTH.1 — record-freshness --check-plans passes on a clean checkout (no
#   materialised design pack) and docs/plans/T18-real-v2-ui.md frontmatter status equals the
#   register's T18 measured_status built; a stale 'proposed' status is refused.
# @verify=RECORDTRUTH.2 — docs/evidence/walk-signed-in-state.md marks the 2026-12-11
#   job_catalogue/job_releases/job_bindings observation as dated history and records the
#   2026-12-22 read-only counts: 36 job_catalogue, 14 job_release, 7 job_binding (3 active);
#   26/1/0 is no longer presented as the current tenant state.
#
# Offline and read-only: no network, no database, no design-pack fetch.
# Each scenario runs alone:
#   bash scripts/ci/tests/record_truth_refresh.sh [RECORDTRUTH.1|RECORDTRUTH.2]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|RECORDTRUTH.1|RECORDTRUTH.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/record_truth_refresh.sh [RECORDTRUTH.1|RECORDTRUTH.2]" >&2
    exit 2
    ;;
esac

python3 -I - "$ROOT" "$want" <<'PY'
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

root = pathlib.Path(sys.argv[1])
want = sys.argv[2]

PLAN = "docs/plans/T18-real-v2-ui.md"
EVIDENCE = "docs/evidence/walk-signed-in-state.md"
SEED = "seed/programme.json"
FRESH = "scripts/ci/record-freshness.py"


def read(rel, base=None):
    path = (base or root) / rel
    if not path.is_file():
        raise AssertionError(f"{rel} is missing")
    return path.read_text(encoding="utf-8")


def tail(text):
    lines = [line for line in (text or "").strip().splitlines() if line.strip()]
    return f": {lines[-1]}" if lines else ""


def run_plans(base):
    proc = subprocess.run(
        ["python3", FRESH, "--check-plans", "--root", str(base)],
        cwd=str(root),
        capture_output=True,
        text=True,
        timeout=180,
        check=False,
    )
    return proc.returncode, (proc.stdout or "") + (proc.stderr or "")


def frontmatter_status(text):
    match = re.match(r"^---\n(.*?)\n---(?:\n|$)", text, re.S)
    if not match:
        raise AssertionError(f"{PLAN} carries no frontmatter block")
    for line in match.group(1).splitlines():
        field = re.match(r"^status:\s*(.*?)\s*$", line)
        if field:
            return field.group(1)
    raise AssertionError(f"{PLAN} frontmatter carries no status field")


def register_measured_status(text, key):
    data = json.loads(text)
    for row in data.get("projects") or []:
        if isinstance(row, dict) and row.get("key") == key:
            meta = row.get("meta") or {}
            return str(meta.get("measured_status") or "")
    raise AssertionError(f"seed/programme.json carries no {key} row")


def check_recordtruth_1():
    problems = []
    status = frontmatter_status(read(PLAN))
    measured = register_measured_status(read(SEED), "T18")
    if status != "built":
        problems.append(f"{PLAN} frontmatter status is {status!r}, expected 'built'")
    if measured != "built":
        problems.append(
            f"seed/programme.json T18 meta.measured_status is {measured!r}, expected 'built'"
        )
    if status != measured:
        problems.append(
            f"T18 frontmatter status {status!r} disagrees with measured_status {measured!r}"
        )

    # A materialised design pack (ignored build output under docs/design/data/) carries its own
    # measured coverage which record-freshness prefers over the committed seed; the clean-checkout
    # fixture below is the authoritative --check-plans run, so only run the root check when no
    # pack is materialised.
    if not (root / "docs/design/data/coverage.json").is_file():
        rc, out = run_plans(root)
        if rc != 0:
            problems.append(f"python3 {FRESH} --check-plans exited {rc}{tail(out)}")

    # Clean-checkout fixture: tracked docs/plans + seed only, no materialised design pack.
    with tempfile.TemporaryDirectory(prefix="record-truth-p1-") as tmp:
        tmp_root = pathlib.Path(tmp)
        shutil.copytree(root / "docs/plans", tmp_root / "docs/plans")
        (tmp_root / "seed").mkdir(parents=True)
        shutil.copy2(root / SEED, tmp_root / SEED)
        if (root / "crates").is_dir():
            (tmp_root / "crates").symlink_to(root / "crates")
        if (tmp_root / "docs/design/data/coverage.json").exists():
            problems.append("clean fixture unexpectedly carries a materialised design pack")
        rc_clean, out_clean = run_plans(tmp_root)
        if rc_clean != 0:
            problems.append(
                f"clean checkout (no design pack) --check-plans exited {rc_clean}"
                f"{tail(out_clean)}"
            )
        # Negative fixture: a stale 'proposed' status must be refused naming the disagreement.
        plan_path = tmp_root / PLAN
        plan_path.write_text(
            re.sub(
                r"(?m)^status:.*$",
                "status: proposed",
                plan_path.read_text(encoding="utf-8"),
                count=1,
            ),
            encoding="utf-8",
        )
        rc_neg, out_neg = run_plans(tmp_root)
        if rc_neg == 0:
            problems.append(
                "negative fixture: T18 frontmatter status 'proposed' was accepted by --check-plans"
            )
        elif "disagrees with the register's measured_status 'built'" not in out_neg:
            problems.append(
                "negative fixture: refusal does not name the T18 status disagreement with 'built'"
            )
    return problems, (
        "checked docs/plans + seed without a materialised design pack; "
        "record-freshness.py --check-plans exits 0; T18 status 'built' equals "
        "register measured_status 'built'; a stale 'proposed' is refused"
    )


def judge_evidence(source):
    problems = []
    lines = source.splitlines()

    hist = [
        (index, line)
        for index, line in enumerate(lines)
        if "job_catalogue" in line and re.search(r"\b26\b", line)
    ]
    if not hist:
        problems.append("no job_catalogue 26-row observation line is recorded")
    for _index, line in hist:
        for name in ("job_catalogue", "job_releases", "job_bindings"):
            if name not in line:
                problems.append(f"the 26/1/0 historical line does not name {name}")
        if "2026-12-11" not in line:
            problems.append(
                "the job_catalogue/job_releases/job_bindings 26/1/0 observation is not "
                "dated 2026-12-11"
            )
        if not re.search(r"(?i)historic|dated|superseded", line):
            problems.append("the 2026-12-11 26/1/0 observation is not marked historical")
        for pattern, label in (
            (r"ready 26", "job_catalogue 26"),
            (r"ready 1\b", "job_releases 1"),
            (r"ready 0\b", "job_bindings 0"),
        ):
            if not re.search(pattern, line):
                problems.append(f"the historical row no longer records {label}")

    heading = None
    for index, line in enumerate(lines):
        if re.match(r"^#{1,6}\s+.*(?:current|2026-12-22)", line, re.I):
            heading = index
            break
    if heading is None:
        problems.append("no current-tenant-counts heading naming the 2026-12-22 measurement")
        section = ""
    else:
        end = len(lines)
        for index in range(heading + 1, len(lines)):
            if re.match(r"^#{1,6}\s+", lines[index]):
                end = index
                break
        section = "\n".join(lines[heading:end])
        if "2026-12-22" not in section:
            problems.append("the current measurement section does not carry the 2026-12-22 date")
        if not re.search(r"(?i)read[- ]only", section):
            problems.append("the current measurement section does not name the read-only source")
        if not re.search(r"\bjob_catalogue\b[^\n]*\b36\b", section):
            problems.append("the current measurement does not record 36 job_catalogue")
        if not re.search(r"\bjob_release\b[^\n]*\b14\b", section):
            problems.append("the current measurement does not record 14 job_release")
        if not re.search(r"\bjob_binding\b[^\n]*\b7\b", section):
            problems.append("the current measurement does not record 7 job_binding")
        if not re.search(r"(?i)\b3\s+active\b", section):
            problems.append("the current measurement does not record 3 active bindings")
        if re.search(r"\bjob_catalogue\b[^\n]*\b26\b", section):
            problems.append("the current measurement still presents 26 job_catalogue as current")
        if re.search(r"\bjob_bindings?\b[^\n]*\b0\b", section):
            problems.append("the current measurement still presents 0 job_binding as current")

    for index, line in enumerate(lines):
        if "job_catalogue" in line and re.search(r"\b26\b", line):
            if "2026-12-11" not in line or not re.search(r"(?i)historic|dated|superseded", line):
                problems.append(
                    f"line {index + 1} presents the 2026-12-11 26-row observation without "
                    "marking it historical"
                )
    return problems


def check_recordtruth_2():
    source = read(EVIDENCE)
    problems = judge_evidence(source)
    if not problems:
        unmarked = source.replace("**2026-12-11 measurement (historical)**", "")
        if unmarked == source or not judge_evidence(unmarked):
            problems.append(
                "negative fixture: an unmarked 2026-12-11 26/1/0 row was accepted"
            )
        stale_count = source.replace("| `job_catalogue` | 36 |", "| `job_catalogue` | 26 |")
        if stale_count == source or not judge_evidence(stale_count):
            problems.append(
                "negative fixture: a current section recording 26 job_catalogue was accepted"
            )
        no_source = re.sub(r"(?i)read[- ]only", "via the UI", source)
        if no_source == source or not judge_evidence(no_source):
            problems.append(
                "negative fixture: current counts without a read-only source were accepted"
            )
    return problems, (
        "the 2026-12-11 26/1/0 observation is marked as dated history; the 2026-12-22 "
        "read-only measurement records 36 job_catalogue, 14 job_release and 7 job_binding "
        "(3 active); a stale current 26-row or non-read-only record is refused"
    )


SCENARIOS = {
    "RECORDTRUTH.1": check_recordtruth_1,
    "RECORDTRUTH.2": check_recordtruth_2,
}

selected = list(SCENARIOS) if want == "all" else [want]
failed = False
for sid in selected:
    try:
        problems, detail = SCENARIOS[sid]()
    except Exception as error:  # noqa: BLE001 — a raised check is a failed scenario
        problems, detail = [f"harness error: {error}"], ""
    if problems:
        failed = True
        for problem in problems:
            print(f"FAIL: {sid} {problem}")
    else:
        print(f"ok: {sid} {detail}")
sys.exit(1 if failed else 0)
PY
