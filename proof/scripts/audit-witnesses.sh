#!/usr/bin/env bash
# @verify=AUDIT-VERDICTS — the conformance audit's falsifiability gate (#2581).
#
# Runs the verdict schema check plus every contradiction witness and every unimplemented
# absence check recorded in proof/audit/verdicts.json. Exits 0 only when:
#   * the corpus is current (every AS document scenario, matching the verdicts document),
#   * every corpus verify id has exactly one verdict matching conformance.json,
#   * each `contradicted` witness exists and FAILS exactly as recorded (exit code and marker),
#   * each `unimplemented` absence command REPRODUCES (exit code and marker).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

python3 -I scripts/proof/conformance-corpus.py --check

python3 -I - "$ROOT" <<'PY'
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
corpus = json.loads((root / "proof/audit/corpus.json").read_text(encoding="utf-8"))
verdicts_doc = json.loads((root / "proof/audit/verdicts.json").read_text(encoding="utf-8"))
conformance = json.loads((root / "proof/audit/conformance.json").read_text(encoding="utf-8"))

CLASSES = ("proven", "extraction-wall", "unimplemented", "contradicted", "spec-mismatch")
errors: list[str] = []

corpus_rows = corpus["scenarios"]
verdicts = verdicts_doc["verdicts"]
by_verify = {}
for row in verdicts:
    verify = row.get("verify")
    if verify in by_verify:
        errors.append(f"duplicate verdict for {verify}")
    by_verify[verify] = row

corpus_ids = {row["verify"] for row in corpus_rows}
expected_total = sum(int(value) for value in verdicts_doc.get("counts", {}).values())
if len(corpus_rows) != expected_total:
    errors.append(
        f"corpus has {len(corpus_rows)} scenarios, expected {expected_total} from verdicts.json"
    )
if set(by_verify) != corpus_ids:
    errors.append(
        f"verdict ids differ from corpus: missing={sorted(corpus_ids - set(by_verify))} "
        f"extra={sorted(set(by_verify) - corpus_ids)}"
    )

counts = {kind: 0 for kind in CLASSES}
for row in corpus_rows:
    verify = row["verify"]
    verdict = by_verify.get(verify)
    if verdict is None:
        continue
    classification = verdict.get("classification")
    if classification not in CLASSES:
        errors.append(f"{verify}: bad classification {classification!r}")
        continue
    counts[classification] += 1
    if verdict.get("source") != row["source"]:
        errors.append(f"{verify}: source {verdict.get('source')!r} != corpus {row['source']!r}")
    if not verdict.get("summary"):
        errors.append(f"{verify}: empty summary")
    evidence = verdict.get("evidence")
    if not isinstance(evidence, list) or not evidence:
        errors.append(f"{verify}: empty evidence")
    if classification == "contradicted":
        witness = verdict.get("witness") or {}
        path = witness.get("path")
        if not path or not (root / path).is_file():
            errors.append(f"{verify}: witness file missing ({path!r})")
        if not witness.get("command") or not witness.get("expect_contains"):
            errors.append(f"{verify}: witness needs command and expect_contains")
        if witness.get("expect_exit", 0) == 0:
            errors.append(f"{verify}: contradicted witness must fail (expect_exit != 0)")
    elif classification == "unimplemented":
        absence = verdict.get("absence") or {}
        if not absence.get("command") or not absence.get("expect_contains"):
            errors.append(f"{verify}: absence needs command and expect_contains")
    elif classification == "proven":
        if not verdict.get("theorem"):
            errors.append(f"{verify}: proven verdict needs a theorem")
    elif classification == "extraction-wall":
        if not verdict.get("blocker"):
            errors.append(f"{verify}: extraction-wall verdict needs a blocker")

if counts != verdicts_doc.get("counts"):
    errors.append(f"verdict counts {verdicts_doc.get('counts')} != computed {counts}")

# conformance.json must mirror the verdicts that extraction-index.py publishes.
conf_rows = conformance.get("scenarios") or []
if len(conf_rows) != expected_total:
    errors.append(
        f"conformance.json has {len(conf_rows)} rows, expected {expected_total}"
    )
conf_by_verify = {row.get("verify"): row for row in conf_rows}
if set(conf_by_verify) != corpus_ids:
    errors.append("conformance.json verify ids differ from corpus")
for verify in sorted(corpus_ids & set(conf_by_verify)):
    verdict = by_verify.get(verify, {})
    conf = conf_by_verify[verify]
    for field in ("verify", "reason", "kind", "source", "evidence"):
        if field not in conf:
            errors.append(f"{verify}: conformance row missing {field}")
    if conf.get("kind") != verdict.get("classification"):
        errors.append(f"{verify}: conformance kind != verdict classification")
    if conf.get("reason") != verdict.get("summary"):
        errors.append(f"{verify}: conformance reason != verdict summary")
    if conf.get("source") != verdict.get("source"):
        errors.append(f"{verify}: conformance source != verdict source")
    if conf.get("evidence") != verdict.get("evidence"):
        errors.append(f"{verify}: conformance evidence != verdict evidence")

# Executable witnesses only: no static source-regex svc-*.py script may remain, and every
# contradicted verdict must point at the executable probe runner.
static_witnesses = sorted(p.name for p in (root / "proof/audit/witnesses").glob("svc-*.py"))
if static_witnesses:
    errors.append(f"static source-regex contradicted witnesses remain: {static_witnesses}")
for verify in sorted(by_verify):
    verdict = by_verify[verify]
    if verdict.get("classification") == "contradicted":
        witness = verdict.get("witness") or {}
        if witness.get("path") != "proof/audit/witnesses/proof_bridge.py":
            errors.append(f"{verify}: witness path is not the executable runner: {witness.get('path')!r}")

def run_check(verify: str, spec: dict, label: str):
    command = spec["command"]
    expect_exit = int(spec.get("expect_exit", 0))
    marker = spec["expect_contains"]
    result = subprocess.run(command, shell=True, cwd=root, capture_output=True, text=True)
    output = (result.stdout or "") + (result.stderr or "")
    if result.returncode != expect_exit:
        return None, (
            f"{verify}: {label} exited {result.returncode}, expected {expect_exit}\n"
            f"  command: {command}\n  output: {output.strip()[:400]}"
        ), None
    if marker not in output:
        return None, (
            f"{verify}: {label} output lacks marker {marker!r}\n"
            f"  command: {command}\n  output: {output.strip()[:400]}"
        ), None
    record = None
    if label == "witness":
        record = {
            "command": command,
            "expect_exit": expect_exit,
            "exit": result.returncode,
            "marker_seen": True,
        }
    return f"PASS {verify} {label} exit={result.returncode} marker={marker!r}", None, record

probe_results = {}
if not errors:
    # Contradiction probes compile/run Rust tests against Postgres and must run one at a time
    # (concurrent cargo invocations fight over the target lock); absence probes are cheap.
    for verify in sorted(by_verify):
        verdict = by_verify[verify]
        if verdict["classification"] == "contradicted":
            line, error, record = run_check(verify, verdict["witness"], "witness")
            if error is not None:
                errors.append(error)
            else:
                print(line)
                if record is not None:
                    probe_results[verify] = record
    for verify in sorted(by_verify):
        verdict = by_verify[verify]
        if verdict["classification"] == "unimplemented":
            line, error, _ = run_check(verify, verdict["absence"], "absence")
            if error is not None:
                errors.append(error)
            else:
                print(line)
    if not errors:
        import importlib.util
        module_path = root / "scripts/proof/probe-record.py"
        spec = importlib.util.spec_from_file_location("probe_record", module_path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        module.write_record(root, probe_results)

if errors:
    print("", file=sys.stderr)
    for error in errors:
        print(f"FAIL: {error}", file=sys.stderr)
    print(f"AUDIT-VERDICTS: {len(errors)} failure(s)", file=sys.stderr)
    sys.exit(1)

print(
    f"AUDIT-VERDICTS: {len(by_verify)} verdicts "
    f"({counts['proven']} proven, {counts['extraction-wall']} extraction-wall, "
    f"{counts['unimplemented']} unimplemented, {counts['contradicted']} contradicted); "
    f"{counts['contradicted']} witness(es) failed as recorded; "
    f"{counts['unimplemented']} absence check(s) reproduced"
)
PY
