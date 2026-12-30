#!/usr/bin/env bash
# conveyor — the acceptance harness of the 2026-12-24 process-flow probe record.
#
# The probe delivered a record, not a feature. These scenarios prove the committed record is
# complete and internally consistent; they do not re-run the probe. Each check also runs against
# altered copies of the record and must refuse every one. Offline: no network, clock or database.
#
# @verify=PFPROBE.1 the record carries the three runs with a result that follows from their steps
# @verify=PFPROBE.2 the recorded document hashes match the recorded bytes, the delivery manifest and the run output
# @verify=PFPROBE.3 the summary page states each run's recorded result, the open findings and the limits, and the manifest declares a document
#
# Usage: bash scripts/ci/tests/process_flow_probe.sh [PFPROBE.1|PFPROBE.2|PFPROBE.3|all]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-all}"
case "$only" in
  all | PFPROBE.1 | PFPROBE.2 | PFPROBE.3) ;;
  *) echo "usage: bash scripts/ci/tests/process_flow_probe.sh [PFPROBE.1..3|all]" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
import base64
import copy
import hashlib
import io
import json
import sys
import tomllib
import zipfile
from pathlib import Path

HOME = Path("docs/evidence/rework/PROCESS-FLOW-PROBE-2026-12-24")
RECORD = json.loads((HOME / "probe-record.json").read_text(encoding="utf-8"))
MANIFEST = tomllib.loads(
    Path("acceptance/programme/PROCESS-FLOW-PROBE-2026-12-24.toml").read_text(encoding="utf-8")
)
PAGE = (HOME / "probe-record.md").read_text(encoding="utf-8")
RUNS = {
    "01a2a547-b540-7197-a0d8-899fe5790d43",
    "01a2a548-597b-71f7-9470-17544da4469d",
    "01a2a548-c67a-78ab-832b-4a2a0ea7fd89",
}


def runs_problems(record, _page):
    found = []
    runs = {run["id"]: run for run in record["runs"]}
    if set(runs) != RUNS or len(record["runs"]) != 3:
        found.append("the record does not carry exactly the three probe runs")
    for run in record["runs"]:
        last = {}
        for step in run["steps"]:
            last[step["position"]] = step
        failed = [step for step in last.values() if step["status"] == "failed"]
        if not last:
            found.append(f"{run['id']} has no steps")
        if (run["status"] == "failed") != bool(failed):
            found.append(f"{run['id']} is {run['status']} but its steps say otherwise")
        for step in failed:
            if not step["error"] or step["error"] not in (run["error_message"] or ""):
                found.append(f"{run['id']} does not report the error of its failed step")
    counts = {
        "runs": len(record["runs"]),
        "succeeded": sum(run["status"] == "succeeded" for run in record["runs"]),
        "failed": sum(run["status"] == "failed" for run in record["runs"]),
        "documents": len(record["documents"]),
    }
    if record["summary"] != counts:
        found.append(f"the summary {record['summary']} is not the counted {counts}")
    return found


def documents_problems(record, _page):
    found = []
    documents = {doc["id"]: doc for doc in record["documents"]}
    content = {}
    for doc in record["documents"]:
        if "content_base64" not in doc:
            if not doc.get("content_withheld"):
                found.append(f"{doc['title']}: no bytes and no reason")
            continue
        content[doc["category"]] = data = base64.b64decode(doc["content_base64"])
        if hashlib.sha256(data).hexdigest() != doc["content_hash"] or len(data) != doc["size_bytes"]:
            found.append(f"{doc['title']}: the bytes do not match the recorded hash and size")
    if not {"delivery-manifest", "package-archive"} <= set(content):
        return found + ["the delivery manifest or the archive carries no bytes"]
    delivery = json.loads(content["delivery-manifest"])
    listed = {entry["document_id"]: entry["content_hash"] for entry in delivery["entries"]}
    expected = {
        doc["id"]: doc["content_hash"]
        for doc in documents.values()
        if doc["category"] != "delivery-manifest"
    }
    if listed != expected:
        found.append("the delivery manifest does not list the recorded documents and hashes")
    output = next(
        step["output"]
        for run in record["runs"]
        for step in run["steps"]
        if step["action"] == "produce.package"
    )
    for name in ("zip", "index", "manifest"):
        doc = documents.get(output[f"{name}_document_id"], {})
        if doc.get("content_hash") != output[f"{name}_content_hash"]:
            found.append(f"the run output's {name} hash is not the recorded document's")
    if output["delivery_source_hash"] != delivery["source_hash"]:
        found.append("the run output's source hash is not the delivery manifest's")
    if zipfile.ZipFile(io.BytesIO(content["package-archive"])).namelist() != ["probe/readme.md"]:
        found.append("the archive does not hold exactly probe/readme.md")
    return found


def page_problems(record, page):
    found = []
    text = " ".join(page.split())
    for run in record["runs"]:
        row = next((line for line in page.splitlines() if line.startswith(f"| `{run['id']}`")), "")
        cell = row.split("|")[3].strip() if row.count("|") >= 4 else ""
        if run["process_key"] not in row or not cell.startswith(run["status"]):
            found.append(f"the page does not state the result of {run['id']}")
    for finding in record["findings"]:
        if f"**{finding['id']} ({finding['status']})**" not in text:
            found.append(f"the page does not state {finding['id']} as {finding['status']}")
        if finding["later_failures"] is not None and (
            f"The same error failed {finding['later_failures']} later runs" not in text
        ):
            found.append(f"the page does not state the later failures of {finding['id']}")
    for limit in ("no product code and no feature", "is synthetic", record["captured_at"]):
        if limit not in text:
            found.append(f"the page does not state: {limit}")
    if record["project"]["evidence_class"] != "document":
        found.append("the record is not declared as a document")
    if MANIFEST["project"]["evidence_class"] != record["project"]["evidence_class"]:
        found.append("the acceptance manifest does not declare the record's evidence class")
    declared = {row["id"]: row["command"] for row in MANIFEST["scenario"]}
    harness = "bash scripts/ci/tests/process_flow_probe.sh"
    if declared != {name: f"{harness} {name}" for name in SCENARIOS}:
        found.append("the acceptance manifest does not bind the three scenarios to this harness")
    return found


def altered(change):
    record = copy.deepcopy(RECORD)
    change(record)
    return record, PAGE


def flip_document(record):
    record["documents"][0]["content_base64"] = base64.b64encode(b"other").decode()


SCENARIOS = {
    "PFPROBE.1": (
        runs_problems,
        [
            altered(lambda r: r["runs"].pop()),
            altered(lambda r: r["runs"][0].update(status="succeeded")),
            altered(lambda r: r["summary"].update(succeeded=3, failed=0)),
        ],
        "three runs, one succeeded and two failed, each result follows from its steps",
    ),
    "PFPROBE.2": (
        documents_problems,
        [
            altered(flip_document),
            altered(lambda r: r["documents"][1].update(content_hash="0" * 64)),
            altered(lambda r: r["documents"].pop(2)),
        ],
        "five documents agree with their bytes, the delivery manifest and the run output",
    ),
    "PFPROBE.3": (
        page_problems,
        [
            (RECORD, PAGE.replace("failed — `coach.not_triaged`", "succeeded")),
            (RECORD, PAGE.replace("**F1 (open)**", "**F1 (closed)**")),
            (RECORD, PAGE.replace("is synthetic", "is ready")),
            altered(lambda r: r["project"].update(evidence_class="behavioural")),
        ],
        "the page states each recorded result, the open findings and the limits; the manifest declares a document",
    ),
}

failed = False
for name, (check, controls, text) in SCENARIOS.items():
    if sys.argv[1] not in ("all", name):
        continue
    problems = check(RECORD, PAGE)
    problems += [
        f"altered copy {index} was accepted"
        for index, control in enumerate(controls, start=1)
        if not check(*control)
    ]
    if problems:
        failed = True
        print(f"FAIL: {name} " + "; ".join(problems))
    else:
        print(f"ok: {name} {text}; {len(controls)} altered copies refused")
sys.exit(1 if failed else 0)
PY
