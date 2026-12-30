#!/usr/bin/env bash
# T14 estate-toolkit catalogue and receipt truth (conveyor#3187).
#
# @verify=T14CAT.1  every SPEC_V2 §12 T14 service and planned draft has one catalogue status/disposition
# @verify=T14CAT.2  discovery and the draft record agree with the manifests; a stale record is refused
# @verify=T14ZERO.1 the zero-use report names every published toolkit and tool version
# @verify=T14ZERO.2 an incomplete or malformed zero-use report is refused naming the toolkit/tool/field
# @verify=T14CALL.1 each published external toolkit's live-call receipt carries its destination answer
# @verify=T14CALL.2 a hollow, error-shaped or mismatched live-call receipt is refused naming the toolkit
# @verify=T14OUT.1  the outage call receipt records the structured 409 refusal for the unbound toolkit
# @verify=T14OUT.2  a hollow or unrelated outage call receipt is refused naming the clause-4 evidence
#
# Usage: bash scripts/ci/tests/t14_estate_toolkit_truth.sh <ID>
#        (no argument runs every scenario)
#
# Offline only: no network, no gh, no cargo. The Python gate is executed on the committed tree and
# on temporary mutated copies (real exit codes and messages). The Rust receipt/draft tests run in
# the PR's ci-public suite; this harness asserts their named validating functions and negative
# fixtures exist in the tree so a deleted assertion cannot pass silently.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|T14CAT.1|T14CAT.2|T14ZERO.1|T14ZERO.2|T14CALL.1|T14CALL.2|T14OUT.1|T14OUT.2) ;;
  *) echo "t14_estate_toolkit_truth: unknown scenario: $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
import contextlib
import importlib.util
import io
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

only = sys.argv[1]
ROOT = pathlib.Path.cwd()
GATE = ROOT / "scripts" / "check-t14-toolkit-gate.py"
RUST = ROOT / "crates" / "actions" / "tests" / "t14_live_receipts.rs"
DRAFTS_RUST = ROOT / "crates" / "actions" / "tests" / "estate_toolkit_drafts.rs"

spec = importlib.util.spec_from_file_location("t14_gate_under_test", GATE)
sys.dont_write_bytecode = True
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

rust_source = RUST.read_text(encoding="utf-8")
drafts_source = DRAFTS_RUST.read_text(encoding="utf-8")


def load_json(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def dump_json(path, doc):
    pathlib.Path(path).write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")


def has(source, needle, label, failures):
    if needle not in source:
        failures.append(f"{label}: missing {needle!r}")


def copy_live(tmp):
    target = pathlib.Path(tmp) / "live"
    shutil.copytree(gate.LIVE, target)
    return target


def run_self_test():
    out = io.StringIO()
    err = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = gate.self_test()
    return code, out.getvalue() + err.getvalue()


def scenario_cat1():
    failures = []
    manifests = gate.all_manifests()
    problems = gate.catalogue_problems()
    if problems:
        failures.extend(problems)
    catalogue = load_json(gate.CATALOGUE)
    subjects = {entry.get("subject"): entry for entry in catalogue.get("entries", [])}
    for subject in gate.REQUIRED_CATALOGUE_SUBJECTS:
        if subject not in subjects:
            failures.append(f"missing required catalogue subject {subject!r}")
    for subject in ("evidence_review", "ahtapol_research_output", "ahtapol_decision_modelling",
                    "ahtapol_guideline_registry", "ahtapol_terminology_broker",
                    "ahtapol_r_stats_sidecar"):
        entry = subjects.get(subject, {})
        if entry.get("status") != "disposition" or not str(entry.get("disposition", "")).startswith("pending_"):
            failures.append(f"{subject} is not a pending draft/action-registration disposition")
    for subject, wanted in (("video_compiler", "absorbed"), ("w2v_orchestrator", "out_of_scope")):
        entry = subjects.get(subject, {})
        if entry.get("disposition") != wanted:
            failures.append(f"{subject} disposition is {entry.get('disposition')!r}, not {wanted!r}")
    if subjects.get("discovery", {}).get("status") != manifests["discovery"]["status"]:
        failures.append("discovery catalogue status disagrees with its manifest")

    # Gate refusal fixture: a catalogue missing evidence_review exits non-zero naming it.
    original = gate.CATALOGUE
    with tempfile.TemporaryDirectory() as tmp:
        broken = {**catalogue, "entries": [e for e in catalogue["entries"] if e.get("subject") != "evidence_review"]}
        path = pathlib.Path(tmp) / "toolkit-catalogue.json"
        dump_json(path, broken)
        gate.CATALOGUE = path
        try:
            code, output = run_self_test()
        finally:
            gate.CATALOGUE = original
        if code == 0 or "evidence_review" not in output:
            failures.append(f"a catalogue missing evidence_review was not refused by name: rc={code} {output[:300]}")

    has(drafts_source, "fn catalogue_problems(", "Rust catalogue test", failures)
    has(drafts_source, "fn the_catalogue_records_every_spec_t14_service_and_draft", "Rust catalogue test", failures)
    has(drafts_source, "evidence_review", "Rust catalogue test", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, f"{len(gate.REQUIRED_CATALOGUE_SUBJECTS)} SPEC subjects and {len(manifests)} manifests catalogued; missing subject refused"


def scenario_cat2():
    failures = []
    manifests = gate.all_manifests()
    problems = gate.draft_problems()
    if problems:
        failures.extend(problems)
    records = load_json(gate.DRAFTS)
    rows = records.get("drafts", [])
    recorded = sorted(row.get("toolkit") for row in rows)
    actual = sorted(key for key, manifest in manifests.items() if manifest.get("status") == "draft")
    if recorded != actual:
        failures.append(f"draft record {recorded} != actual seed drafts {actual}")
    # discovery status agrees with its live receipts / D56-D60 record.
    catalogue = {e.get("subject"): e for e in load_json(gate.CATALOGUE)["entries"]}
    discovery = catalogue.get("discovery", {})
    if discovery.get("status") != manifests["discovery"].get("status") or "D56" not in str(discovery.get("governing_decision", "")):
        failures.append("discovery entry disagrees with its manifest or omits the D56/D60 decision")
    if not (gate.LIVE / "2026-12-07" / "14-call-discovery.json").is_file():
        failures.append("discovery live-call receipt is missing")

    original = gate.DRAFTS
    cases = []
    stale = {"drafts": [{"toolkit": "retrieval", "decision": "draft_by_design", "reason": "stale"}]}
    cases.append(("published retrieval as draft_by_design", stale, ["retrieval", "published"]))
    draft_toolkit = rows[0].get("toolkit") if rows else "media_production"
    missing = {"drafts": [row for row in rows if row.get("toolkit") != draft_toolkit]}
    cases.append((f"missing {draft_toolkit} draft", missing, [draft_toolkit, "unclassified"]))
    removed = {"drafts": rows + [{"toolkit": "artifacts", "decision": "draft_by_design", "reason": "removed"}]}
    cases.append(("removed manifest artifacts", removed, ["artifacts"]))
    unclassified_rows = [dict(row) for row in rows]
    for row in unclassified_rows:
        if row.get("toolkit") == draft_toolkit:
            row.pop("decision", None)
    cases.append((f"unclassified {draft_toolkit} draft", {"drafts": unclassified_rows}, [draft_toolkit, "unclassified"]))
    with tempfile.TemporaryDirectory() as tmp:
        for label, doc, needles in cases:
            path = pathlib.Path(tmp) / "drafts.json"
            dump_json(path, doc)
            gate.DRAFTS = path
            try:
                got = gate.draft_problems()
            finally:
                gate.DRAFTS = original
            if not any(all(needle in problem for needle in needles) for problem in got):
                failures.append(f"{label} was not refused naming {needles}: {got}")

    has(drafts_source, "fn draft_record_problems(", "Rust draft test", failures)
    has(drafts_source, "the_draft_record_matches_the_seed_manifests", "Rust draft test", failures)
    has(drafts_source, "draft_by_design", "Rust draft test", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, f"draft record matches {actual}; stale/removed/unclassified records refused naming the toolkit"


def scenario_zero1():
    failures = []
    manifests = gate.all_manifests()
    report_path = gate._newest_dated_file("02b-zero-use-after.json")
    if report_path is None:
        failures.append("no checked-in zero-use report in a dated gate run")
        report = None
    else:
        report = load_json(report_path)
        problems = gate.zero_use_problems(manifests, report)
        if problems:
            failures.extend(problems)
        if not isinstance(report.get("window_days"), int) or not 1 <= report.get("window_days", 0) <= 365:
            failures.append("zero-use report names no valid window_days")
        if not isinstance(report.get("since"), str) or not report.get("since"):
            failures.append("zero-use report names no since window start")
    code, output = run_self_test()
    if code != 0:
        failures.append(f"gate self-test exited {code}: {output[:300]}")
    has(rust_source, "fn zero_use_problems(", "Rust zero-use test", failures)
    has(rust_source, "02b-zero-use-after.json", "Rust zero-use test", failures)
    for needle in ("last_call_at", "window_days", "zero_use"):
        has(rust_source, needle, "Rust zero-use test", failures)
    if failures:
        return False, "; ".join(failures[:6])
    published = [m for m in manifests.values() if m.get("status") == "published"]
    return True, (f"{report_path.relative_to(ROOT)}: {len(report['rows'])} rows over "
                  f"{len({row['toolkit'] for row in report['rows']})} toolkits "
                  f"({len(published)} published), window_days={report['window_days']}, "
                  f"zero_use={len(report.get('zero_use', []))}; gate self-test exit 0")


def with_live_copy(mutate_cases):
    results = []
    with tempfile.TemporaryDirectory() as tmp:
        live = copy_live(tmp)
        original = gate.LIVE
        gate.LIVE = live
        try:
            for label, mutate, needles in mutate_cases:
                backups = mutate(live)
                try:
                    code, output = run_self_test()
                finally:
                    for path, text in backups.items():
                        path.write_text(text, encoding="utf-8")
                results.append((label, code, output, needles))
        finally:
            gate.LIVE = original
    return results


def newest_named(live, name):
    for day in sorted((p for p in live.iterdir() if p.is_dir()), reverse=True):
        path = day / name
        if path.is_file():
            return path
    return None


def scenario_zero2():
    failures = []
    report_name = "02b-zero-use-after.json"

    def remove_toolkit(live):
        path = newest_named(live, report_name)
        text = path.read_text(encoding="utf-8")
        doc = json.loads(text)
        doc["rows"] = [row for row in doc["rows"] if row.get("toolkit") != "webscraper"]
        dump_json(path, doc)
        return {path: text}

    def remove_owner(live):
        path = newest_named(live, report_name)
        text = path.read_text(encoding="utf-8")
        doc = json.loads(text)
        doc["rows"][0].pop("owner", None)
        dump_json(path, doc)
        return {path: text}

    def inconsistent_zero_use(live):
        path = newest_named(live, report_name)
        text = path.read_text(encoding="utf-8")
        doc = json.loads(text)
        row = next(row for row in doc["rows"] if row.get("calls") == 0)
        row["zero_use"] = False
        dump_json(path, doc)
        return {path: text}

    def no_window(live):
        path = newest_named(live, report_name)
        text = path.read_text(encoding="utf-8")
        doc = json.loads(text)
        doc.pop("window_days", None)
        dump_json(path, doc)
        return {path: text}

    cases = [
        ("missing webscraper", remove_toolkit, ["webscraper", "tool"]),
        ("missing owner field", remove_owner, ["owner", "zero-use row"]),
        ("inconsistent zero_use", inconsistent_zero_use, ["inconsistent", "zero_use"]),
        ("missing window_days", no_window, ["window_days"]),
    ]
    for label, code, output, needles in with_live_copy(cases):
        if code == 0 or not all(needle in output for needle in needles):
            failures.append(f"{label}: gate did not refuse naming {needles}: rc={code} {output[:300]}")
    has(rust_source, "fn zero_use_problems(", "Rust zero-use test", failures)
    for needle in ("missing required field", "inconsistent", "window_days", "zero-use report is missing published toolkit"):
        has(rust_source, needle, "Rust zero-use negative fixtures", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, "gate exits 1 naming webscraper/tool, owner field, inconsistent zero_use and window_days; Rust negative fixtures present"


def scenario_call1():
    failures = []
    manifests = gate.all_manifests()
    days = gate._all_dated_dirs()
    checked = []
    for key, manifest in sorted(manifests.items()):
        if manifest.get("status") != "published" or manifest.get("destination") == "internal":
            continue
        validated = None
        first_problems = []
        for day in days:
            problems = gate.external_call_problems(manifest, day)
            if not problems:
                validated = day
                break
            if not first_problems:
                first_problems = problems
        if validated is None:
            failures.append(f"{key}: no content-verified live call: {first_problems}")
        else:
            checked.append(f"{key}@{validated.name}")
    if len(checked) < 11:
        failures.append(f"only {len(checked)} external published toolkits verified: {checked}")
    for needle in ("fn external_call_problems(", "fn external_receipt_problems(",
                   "fn external_success_problems(", "fn external_request_problems(",
                   "destination answer has no", "recorded request names tool"):
        has(rust_source, needle, "Rust external-call test", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, f"{len(checked)} published external toolkits carry destination answers + matching inputs: {', '.join(checked)}"


def scenario_call2():
    failures = []
    original = gate.LIVE
    with tempfile.TemporaryDirectory() as tmp:
        live = copy_live(tmp)
        gate.LIVE = live
        try:
            def mutate_json(path, update):
                text = path.read_text(encoding="utf-8")
                doc = json.loads(text)
                update(doc)
                dump_json(path, doc)
                return {path: text}

            cases = []
            coding = live / "2026-11-26" / "14-call-coding.json"
            cases.append(("empty coding receipt", coding, lambda d: d.clear(), ["coding", "non-empty JSON object"]))
            retrieval = live / "2026-11-26" / "14-call-retrieval.json"
            cases.append(("arbitrary retrieval receipt", retrieval, lambda d: (d.clear(), d.update({"foo": 1})), ["retrieval", "destination answer"]))
            speech = live / "2026-11-26" / "14-call-speech.json"
            cases.append(("error speech receipt", speech, lambda d: (d.clear(), d.update({"error": "boom"})), ["speech", "error/refusal"]))
            web_input = live / "2026-12-06" / "14-call-webscraper-input.json"
            cases.append(("mismatched webscraper input", web_input,
                          lambda d: d["input"].update({"url": "https://other.example"}), ["webscraper", "does not match"]))
            lean_input = live / "2026-12-07" / "14-call-lean4-input.json"
            cases.append(("wrong lean4 tool", lean_input,
                          lambda d: d.update({"input": {"run_id": "r", "tool": "coding.jobs_get", "input": {"source": "#check Nat"}}}),
                          ["lean4", "recorded request names tool"]))
            for label, path, update, needles in cases:
                backup = mutate_json(path, update)
                try:
                    code, output = run_self_test()
                finally:
                    for p, t in backup.items():
                        p.write_text(t, encoding="utf-8")
                if code == 0 or not all(needle in output for needle in needles):
                    failures.append(f"{label}: gate did not refuse naming {needles}: rc={code} {output[:300]}")
        finally:
            gate.LIVE = original
    for needle in ("external_receipt_problems(", "foo", "error/refusal", "does not match",
                   "recorded request names tool"):
        has(rust_source, needle, "Rust external-call negative fixtures", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, "gate exits 1 naming coding/retrieval/speech/webscraper/lean4 for hollow, arbitrary, error, wrong-tool and mismatched receipts; Rust fixtures present"


def scenario_out1():
    failures = []
    manifests = gate.all_manifests()
    path = gate._newest_dated_file("33-call-outage-2.json")
    if path is None:
        return False, "no dated structured 33-call-outage-2.json receipt"
    receipt = load_json(path)
    probe = load_json(gate.LIVE / gate.OUTAGE_PROBE)
    problems = gate.outage_call_problems(manifests, receipt, probe)
    if problems:
        failures.extend(problems)
    if receipt.get("status") != 409:
        failures.append("outage call receipt is not a 409 refusal")
    for field in ("toolkit", "tool", "run_id", "refusal_class", "reason", "probe_receipt"):
        if not receipt.get(field):
            failures.append(f"outage call receipt names no {field}")
    probe_keys = {row.get("key") for row in probe.get("toolkits", [])
                  if row.get("probe") == "unreachable" and (row.get("bindings_disabled") or 0) >= 1}
    if receipt.get("toolkit") not in probe_keys:
        failures.append(f"outage receipt toolkit {receipt.get('toolkit')!r} is not tied to probe unreachable {sorted(probe_keys)}")
    code, output = run_self_test()
    if code != 0:
        failures.append(f"gate self-test exited {code}: {output[:300]}")
    for needle in ("fn outage_call_problems(", "clause-4", "409", "refusal_class", "probe_receipt"):
        has(rust_source, needle, "Rust outage-test", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, (f"{path.relative_to(ROOT)}: toolkit={receipt['toolkit']} tool={receipt['tool']} "
                  f"status=409 refusal_class={receipt['refusal_class']} tied to probe unreachable {sorted(probe_keys)}")


def scenario_out2():
    failures = []
    original = gate.LIVE
    with tempfile.TemporaryDirectory() as tmp:
        live = copy_live(tmp)
        gate.LIVE = live
        try:
            path = newest_named(live, "33-call-outage-2.json")
            if path is None:
                failures.append("fixture live tree has no 33-call-outage-2.json")
                return False, "; ".join(failures)
            good_text = path.read_text(encoding="utf-8")
            good = json.loads(good_text)

            def run_case(label, write, needles):
                try:
                    write()
                    code, output = run_self_test()
                finally:
                    path.write_text(good_text, encoding="utf-8")
                if code == 0 or not all(needle in output for needle in needles):
                    failures.append(f"{label}: gate did not refuse naming {needles}: rc={code} {output[:300]}")

            run_case("missing receipt", lambda: path.unlink(), ["clause-4", "outage call receipt"])
            run_case("empty receipt", lambda: path.write_text("", encoding="utf-8"), ["clause-4", "empty"])
            run_case("plain-text receipt", lambda: path.write_text("error: tools.call refused (409): run x has no published binding for scientific.meta_analysis\n", encoding="utf-8"), ["clause-4", "not structured JSON"])
            wrong = dict(good)
            wrong["toolkit"] = "coding"
            wrong["tool"] = "coding.jobs_get"
            run_case("wrong toolkit/tool", lambda: dump_json(path, wrong), ["clause-4", "coding"])
            no_409 = dict(good)
            no_409["status"] = 500
            run_case("no 409 refusal", lambda: dump_json(path, no_409), ["clause-4", "409"])
        finally:
            gate.LIVE = original
    for needle in ("fn outage_call_problems(", "clause-4", "409", "Value::Null", "wrong toolkit"):
        has(rust_source, needle, "Rust outage negative fixtures", failures)
    if failures:
        return False, "; ".join(failures[:6])
    return True, "gate exits 1 naming clause-4 evidence for missing, empty, plain-text, wrong-toolkit/tool and no-409 receipts; Rust fixtures present"


SCENARIOS = {
    "T14CAT.1": scenario_cat1,
    "T14CAT.2": scenario_cat2,
    "T14ZERO.1": scenario_zero1,
    "T14ZERO.2": scenario_zero2,
    "T14CALL.1": scenario_call1,
    "T14CALL.2": scenario_call2,
    "T14OUT.1": scenario_out1,
    "T14OUT.2": scenario_out2,
}

requested = [only] if only else list(SCENARIOS)
failed = False
for scenario_id in requested:
    good, message = SCENARIOS[scenario_id]()
    if good:
        print(f"ok: {scenario_id} {message}")
    else:
        failed = True
        print(f"FAIL: {scenario_id} {message}")
sys.exit(1 if failed else 0)
PY
