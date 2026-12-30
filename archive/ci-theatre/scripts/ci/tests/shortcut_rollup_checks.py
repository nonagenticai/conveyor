#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Static, content-bound and mutation-control checks for conveyor#2961 RUP-SHORTCUT.*.

The executable checks (cargo tests, Playwright, shell gates, self-tests) live in
`shortcut_rollup.sh`; this helper holds the repository-state assertions and the
negative controls that prove each assertion fails on the baseline shape (a
placeholder, an untyped refusal, a silent skip, a swallowed error, a discarded theme).

Usage:
    python3 -I scripts/ci/tests/shortcut_rollup_checks.py RUP-SHORTCUT.<n> [root]
Exit 0 when every check for the scenario passes, 1 otherwise.
"""
from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

EVIDENCE_DIR = "docs/evidence/rework"


def _read(root: Path, rel: str) -> str:
    return (root / rel).read_text(encoding="utf-8")


def _exists(root: Path, rel: str) -> bool:
    return (root / rel).is_file()


def _need(errs, cond: bool, msg: str) -> None:
    if not cond:
        errs.append(msg)


def _lineage(root: Path):
    path = root / "docs/evidence/rework/shortcut-closure-lineage.json"
    if not path.is_file():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def _all_edits(data):
    for kind, bucket in (("issue", data.get("issues", {})), ("pr", data.get("pull_requests", {}))):
        for key, entry in bucket.items():
            for edit in entry.get("edits", []):
                yield kind, key, entry, edit


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.1 / .2 — closure evidence and lineage
# ---------------------------------------------------------------------------


def placeholder_errors(issues: dict, text: str):
    """Predictable detector shared by the check and its mutation control."""
    errs = []
    lowered = text.lower()
    if "to fill" in lowered:
        errs.append(f"issue #{issues}: placeholder `to fill` remained in corrected text")
    if "the named evidence" in lowered:
        errs.append(f"issue #{issues}: placeholder `the named evidence` remained in corrected text")
    if "runtime e2e not re-run" in lowered:
        errs.append(f"issue #{issues}: open `Runtime e2e not re-run` item remained")
    return errs


def check_1(root: Path):
    errs = []
    _need(errs, _exists(root, "scripts/ci/tests/no_timers_gate.sh"), "missing scripts/ci/tests/no_timers_gate.sh")
    _need(errs, _exists(root, "crates/domain/tests/inference_report.rs"), "missing crates/domain/tests/inference_report.rs")
    dom = _read(root, "crates/domain/tests/inference_report.rs") if _exists(root, "crates/domain/tests/inference_report.rs") else ""
    _need(errs, "fn an_unknown_bucket_is_separate_in_every_aggregate" in dom, "domain test fn an_unknown_bucket_is_separate_in_every_aggregate missing")
    _need(errs, "RESC.2" in dom, "domain test not tagged @verify=RESC.2")
    inf = _read(root, "crates/domain/src/inference.rs")
    _need(errs, "tally_cache_classes" in inf or "CacheTally" in inf, "pure cache tally helper missing from crates/domain/src/inference.rs")
    api = _read(root, "crates/api/tests/meetings_authoring.rs")
    _need(errs, "fn policy_publish_versions_meeting_type" in api, "real RESC.1 test policy_publish_versions_meeting_type missing")
    data = _lineage(root)
    if data is None:
        errs.append("missing docs/evidence/rework/shortcut-closure-lineage.json")
        return errs
    scenarios = data.get("scenarios", {})
    _need(errs, "RUP-SHORTCUT.1" in scenarios, "lineage has no RUP-SHORTCUT.1 scenario entry")
    for issue in ("2233", "2234", "2236"):
        entry = data.get("issues", {}).get(issue)
        _need(errs, entry is not None and bool(entry.get("edits")), f"lineage has no edits for issue #{issue}")
        if entry:
            for edit in entry.get("edits", []):
                _need(errs, edit.get("old") != edit.get("new"), f"issue #{issue} edit is a no-op")
                errs.extend(placeholder_errors(issue, edit.get("new", "")))
                _need(errs, "to fill" not in edit.get("new", "").lower(), f"issue #{issue} corrected row still says to fill")
    pr = data.get("pull_requests", {}).get("2254")
    _need(errs, pr is not None and bool(pr.get("edits")), "lineage has no edits for PR #2254")
    if pr:
        joined = "\n".join(e.get("new", "") for e in pr.get("edits", []))
        _need(errs, "policy_publish_versions_meeting_type" in joined, "PR #2254 RESC.1 correction does not name policy_publish_versions_meeting_type")
        _need(errs, "no_timers_gate.sh" in joined, "PR #2254 RESA.1 correction does not name no_timers_gate.sh")
        _need(errs, "inference_report.rs" in joined, "PR #2254 RESC.2 correction does not name inference_report.rs")
        errs.extend(placeholder_errors("PR #2254", joined))
    # Negative control: a corrected row with a reintroduced placeholder must be rejected.
    sample = placeholder_errors("mutation", "| `@verify=RESC.1` | `to fill` |")
    _need(errs, bool(sample), "mutation control: placeholder detector did not reject `to fill`")
    return errs


def check_2(root: Path):
    errs = []
    specs = [
        "apps/web/e2e/board.spec.ts",
        "apps/web/e2e/cockpit.spec.ts",
        "apps/web/e2e/shell-login.spec.ts",
        "apps/web/e2e/editor.spec.ts",
        "apps/web/e2e/eval-report.spec.ts",
        "apps/web/e2e/eval-signoff.spec.ts",
        "apps/web/e2e/eval-hillclimb.spec.ts",
        "apps/web/e2e/inference-usage.spec.ts",
    ]
    for spec in specs:
        _need(errs, _exists(root, spec), f"named Playwright spec missing: {spec}")
    web = _read(root, ".github/workflows/web.yml")
    _need(errs, "npx playwright test --reporter=list,junit" in web, "web.yml does not run the full Playwright suite")
    data = _lineage(root)
    if data is None:
        errs.append("missing docs/evidence/rework/shortcut-closure-lineage.json")
        return errs
    _need(errs, "RUP-SHORTCUT.2" in data.get("scenarios", {}), "lineage has no RUP-SHORTCUT.2 scenario entry")
    for issue in ("6", "7", "27", "28"):
        entry = data.get("issues", {}).get(issue)
        _need(errs, entry is not None and bool(entry.get("edits")), f"lineage has no edits for issue #{issue}")
        if entry:
            for edit in entry.get("edits", []):
                errs.extend(placeholder_errors(issue, edit.get("new", "")))
                _need(errs, edit.get("old") != edit.get("new"), f"issue #{issue} edit is a no-op")
            joined = "\n".join(e.get("new", "") for e in entry.get("edits", []))
            _need(errs, bool(re.search(r"run\s+\d{8,}|workflow run \d{8,}|web\.yml.*\d{8,}", joined, re.I)), f"issue #{issue} evidence names no concrete green web.yml run")
    pr = data.get("pull_requests", {}).get("506")
    _need(errs, pr is not None and bool(pr.get("edits")), "lineage has no edits for PR #506")
    if pr:
        joined = "\n".join(e.get("new", "") for e in pr.get("edits", []))
        errs.extend(placeholder_errors("PR #506", joined))
        _need(errs, "web.yml" in joined and "npx playwright test" in joined, "PR #506 correction does not name web.yml and the Playwright command")
        _need(errs, "Runtime e2e not re-run" not in joined, "PR #506 still carries the open Runtime e2e item")
    truth = data.get("scenarios", {}).get("RUP-SHORTCUT.2", {}).get("web_e2e_truth", {})
    run = truth.get("green_main_run", {})
    _need(errs, bool(run.get("run_id")) and len(str(run.get("sha", ""))) == 40, "lineage web_e2e_truth lacks a green run id and full sha")
    # Negative control: the same detector must reject the baseline PR #506 text.
    sample = placeholder_errors("mutation", "the named evidence; Runtime e2e not re-run in this session")
    _need(errs, len(sample) >= 1, "mutation control: placeholder detector did not reject the baseline PR #506 claims")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.3 / .4 / .5 — browser recording truth
# ---------------------------------------------------------------------------


def headful_errors(media: str, record: str):
    errs = []
    if "headful_not_supported" not in media:
        errs.append("actions layer does not carry the typed headful_not_supported code")
    if "HEADFUL_REFUSAL" not in media:
        errs.append("actions layer does not use HEADFUL_REFUSAL")
    if 'invalid_value' in media and 'headful is not implemented; the image has no display' in media:
        errs.append("actions layer still rejects headful with the generic invalid_value message")
    if 'pub const HEADFUL: &str = "headful_not_supported"' not in record:
        errs.append("executor code::HEADFUL is not headful_not_supported")
    if "fn headful_and_headless_false_are_refused_with_the_typed_code" not in media:
        errs.append("action-layer typed refusal test missing")
    if "fn headful_and_headless_false_are_refused_with_the_typed_code" not in record:
        errs.append("executor typed refusal test missing")
    return errs


def check_3(root: Path):
    errs = []
    media = _read(root, "crates/actions/src/media.rs")
    record = _read(root, "apps/media/src/browser/record.rs")
    errs.extend(headful_errors(media, record))
    rec_test = _read(root, "apps/media/tests/browser_record.rs")
    _need(errs, "async fn capture_options_apply" in rec_test, "capture_options_apply test missing")
    _need(errs, "headful" in rec_test, "capture_options_apply does not exercise headful")
    decision = root / "docs/evidence/rework/headful-owner-decision-2026-12-17.md"
    _need(errs, decision.is_file(), "owner decision record for headful narrowing missing")
    if decision.is_file():
        text = decision.read_text(encoding="utf-8")
        _need(errs, "2026-12-17" in text and "headful_not_supported" in text and "#2438" in text, "owner decision record lacks date/code/#2438")
    # Mutation control: reintroducing the baseline generic refusal must fail the check.
    mutated_media = media.replace("HEADFUL_REFUSAL", '"invalid_value"').replace(
        "headful is not supported (headful_not_supported)", "headful is not implemented; the image has no display"
    )
    _need(errs, bool(headful_errors(mutated_media, record)), "mutation control: baseline generic headful refusal still passes")
    return errs


def remote_errors(record: str, steps: str, test: str):
    errs = []
    if "record_live(&plan" not in record:
        errs.append("record.rs no longer routes a page through record_live")
    if "Page::Remote" not in record:
        errs.append("record.rs has no Page::Remote handling")
    if "fill_duration" not in steps:
        errs.append("live path lacks wall-clock frame fill for routed remote recordings")
    for fn in ("remote_scroll_config_is_applied_live", "remote_interaction_steps_are_applied_live"):
        if fn not in test:
            errs.append(f"browser_record.rs lacks the loopback test {fn}")
    if "unwired" in record.lower():
        errs.append("record.rs marks remote options unwired")
    return errs


def check_4(root: Path):
    errs = []
    record = _read(root, "apps/media/src/browser/record.rs")
    steps = _read(root, "apps/media/src/browser/steps.rs")
    test = _read(root, "apps/media/tests/browser_record.rs")
    errs.extend(remote_errors(record, steps, test))
    mutated = record.replace("record_live(&plan", "unwire_remote(&plan")
    _need(errs, bool(remote_errors(mutated, steps, test)), "mutation control: dropping the live route still passes")
    return errs


def step_errors(record: str, test: str):
    errs = []
    if "data-conveyor-warnings" not in record:
        errs.append("injected script does not publish warnings")
    if "st.timeout_ms" not in record:
        errs.append("injected script never reads st.timeout_ms")
    if 'result["warnings"]' not in record:
        errs.append("result never carries the warnings array")
    if "parse_injected_warnings" not in record:
        errs.append("no --dump-dom warning reader")
    for fn in (
        "delayed_selector_is_polled_within_timeout",
        "missing_selector_warns_and_later_step_still_applies",
        "screen_capture_failures_warn_and_screenshot_still_lands",
    ):
        if fn not in test:
            errs.append(f"browser_record.rs lacks the failure test {fn}")
    if "async fn record_screens" in record:
        body = record.split("async fn record_screens", 1)[1].split("\nasync fn ", 1)[0]
        if body.count("&mut warnings") < 5 or "push_warning" not in body:
            errs.append("record_screens does not push a warning for each failed capture step")
    return errs


def check_5(root: Path):
    errs = []
    record = _read(root, "apps/media/src/browser/record.rs")
    test = _read(root, "apps/media/tests/browser_record.rs")
    errs.extend(step_errors(record, test))
    mutated = record.replace("st.timeout_ms", "undefined_timeout")
    _need(errs, bool(step_errors(mutated, test)), "mutation control: a timeout-ignoring script still passes")
    mutated_capture = record.replace("&mut warnings", "&mut __nothing")
    _need(errs, bool(step_errors(mutated_capture, test)), "mutation control: dropping capture warnings still passes")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.6 — content-bound audit gates
# ---------------------------------------------------------------------------


def check_6(root: Path):
    errs = []
    gates = {
        "T16": ("acceptance/programme/T16.toml", "scripts/check-t16-sop-gate.py", "T16-sop-gate.json"),
        "T2": ("acceptance/programme/T2.toml", "scripts/check-t2-decision-ladder-gate.py", "T2-gate.json"),
        "T4": ("acceptance/programme/T4.toml", "scripts/check-t4-coach-gate.py", "T4-coach-gate.json"),
        "GEMBA-WALK": ("acceptance/programme/GEMBA-WALK.toml", "scripts/check-gemba-walk-gate.py", "GEMBA-WALK-gate.json"),
    }
    for name, (manifest, script, evidence) in gates.items():
        if not _exists(root, manifest) or not _exists(root, script):
            errs.append(f"{name}: manifest or gate script missing")
            continue
        toml = _read(root, manifest)
        _need(errs, "--check" in toml, f"{name}: manifest does not invoke --check")
        _need(errs, "--self-test" not in toml.split("gate_checks", 1)[-1] if "gate_checks" in toml else "--self-test" not in toml,
              f"{name}: manifest still invokes --self-test only")
        py = _read(root, script)
        _need(errs, "--evidence" in py, f"{name}: gate script has no --evidence for negative controls")
        _need(errs, "--run" in py, f"{name}: gate script has no honest --run generator")
        _need(errs, "rev-parse" not in py, f"{name}: gate script still compares evidence.commit to HEAD")
        _need(errs, "sha256" in py, f"{name}: gate script does not compare content digests")
        _need(errs, "import subprocess" in py, f"{name}: --run uses subprocess without importing it")
        _need(errs, _exists(root, f"{EVIDENCE_DIR}/{evidence}"), f"{name}: committed evidence {EVIDENCE_DIR}/{evidence} is missing")
    _need(errs, _exists(root, "scripts/ci/gate_evidence.py"), "shared content-bound evidence helper missing")
    _need(errs, _exists(root, "scripts/ci/tests/test_gate_evidence.py"), "negative-control test test_gate_evidence.py missing")
    _need(errs, _exists(root, f"{EVIDENCE_DIR}/gate-evidence.schema.json"), "gate-evidence schema missing")
    _need(errs, _exists(root, ".github/workflows/gate-evidence.yml"), "gate-evidence workflow missing")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.7 — self-tests and CI visibility
# ---------------------------------------------------------------------------


def check_7(root: Path):
    errs = []
    design = _read(root, "scripts/ci/design-pack.sh")
    _need(errs, "programme-record.py --self-test" in design, "design-pack DATA does not invoke programme-record.py --self-test")
    _need(errs, "pmo-review.py --self-test" in design, "design-pack DATA does not invoke pmo-review.py --self-test")
    ci = _read(root, ".github/workflows/ci-public.yml")
    _need(errs, "design-pack.sh --data" in ci, "ci-public.yml does not run design-pack.sh --data")
    pmo = _read(root, "scripts/ci/pmo-review.py")
    _need(errs, "--self-test" in pmo and "SELF-TEST OK" in pmo, "pmo-review.py lacks a real --self-test flag")
    _need(errs, "--self-test" in _read(root, "scripts/programme-record.py"), "programme-record.py --self-test missing")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.8 — real-browser tests hard-fail
# ---------------------------------------------------------------------------


def skip_errors(record: str, produce: str, e2e: str):
    errs = []
    for name, text in (("browser_record.rs", record), ("browser_produce.rs", produce), ("browser_e2e.rs", e2e)):
        if "precondition failed: missing required tool" not in text:
            errs.append(f"{name} does not hard-fail on a missing prerequisite")
        if re.search(r'eprintln!\([^)]*skipping', text, re.I):
            errs.append(f"{name} still prints a silent skip message")
        if re.search(r'eprintln!\([^)]*skipping[^)]*\);\s*\n\s*return;', text):
            errs.append(f"{name} still returns success without running")
    return errs


def check_8(root: Path):
    errs = []
    ci = _read(root, ".github/workflows/ci-public.yml")
    _need(errs, "CHROME_BIN: /opt/google/chrome/chrome" in ci, "checks-shard does not set CHROME_BIN to the preinstalled Chrome")
    _need(errs, "apt-get install -y --no-install-recommends ffmpeg" in ci, "checks-shard does not install ffmpeg/ffprobe")
    if "sudo rm -rf /usr/share/dotnet" in ci:
        block = ci.split("sudo rm -rf /usr/share/dotnet", 1)[1].split("docker image prune", 1)[0]
        _need(errs, "/opt/google" not in block, "reclaim step still deletes /opt/google (the browser the tests require)")
    record = _read(root, "apps/media/tests/browser_record.rs")
    produce = _read(root, "apps/media/tests/browser_produce.rs")
    e2e = _read(root, "apps/media/tests/browser_e2e.rs")
    errs.extend(skip_errors(record, produce, e2e))
    # Negative control: restore the baseline silent skip and the check must fail.
    mutated = record.replace(
        "precondition failed: missing required tool",
        "skipping the scripted flow recording",
    ) + '\nfn _m() { let _ = 0; }'
    _need(errs, bool(skip_errors(mutated, produce, e2e)), "mutation control: a silent skip still passes")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.9 — live receipts
# ---------------------------------------------------------------------------


def _sum_delta(delta: dict) -> float:
    total = 0.0
    for value in delta.values():
        if isinstance(value, (int, float)):
            total += value
    return total


def messages_receipt_errors(receipt: dict):
    errs = []
    delta = receipt.get("metrics", {}).get("delta", {})
    if not delta:
        errs.append("messages receipt has no metric delta")
    elif _sum_delta(delta) <= 0:
        errs.append("messages receipt metric delta is not positive")
    digest = str(receipt.get("deployed", {}).get("digest", ""))
    if not re.match(r"^sha256:[0-9a-f]{64}$", digest):
        errs.append("messages receipt does not name the deployed image digest")
    if receipt.get("metrics", {}).get("assertion", {}).get("delta_positive") is not True:
        errs.append("messages receipt assertion delta_positive is not true")
    if "inference_router_tokens_total" not in json.dumps(receipt):
        errs.append("messages receipt does not record inference_router_tokens_total")
    return errs


def deck_receipt_errors(root: Path):
    errs = []
    base = root / "docs/evidence/live"
    dirs = sorted(p for p in base.glob("decks-animate-*") if p.is_dir()) if base.is_dir() else []
    if not dirs:
        return ["no docs/evidence/live/decks-animate-* receipt directory"]
    pptx_files = list(dirs[-1].glob("*.pptx"))
    if not pptx_files:
        errs.append("no animated PPTX fixture in the deck receipt directory")
        pptx_sha = ""
    else:
        pptx_sha = hashlib.sha256(pptx_files[0].read_bytes()).hexdigest()
    json_files = list(dirs[-1].glob("*.json")) + list(dirs[-1].glob("*.md"))
    if not json_files:
        errs.append("no deck reader receipt (json/md) in the deck receipt directory")
        return errs
    text = "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in json_files)
    if "LibreOffice" not in text and "PowerPoint" not in text:
        errs.append("deck receipt names no real reader")
    if "26.8" not in text and "Microsoft" not in text and "PowerPoint" not in text:
        errs.append("deck receipt names no reader version")
    if pptx_sha and pptx_sha not in text:
        errs.append("deck receipt does not record the fixture sha256")
    if not re.search(r"transition|entrance|animat", text, re.I):
        errs.append("deck receipt records no transitions/entrances")
    if re.search(r"not verified|NOT VERIFIED|unverified", text):
        errs.append("deck receipt marks the playback as not verified")
    claims = root / "docs/evidence/claims/decks.animate.json"
    if not claims.is_file() or "docs/evidence/live/decks-animate" not in claims.read_text(encoding="utf-8"):
        errs.append("docs/evidence/claims/decks.animate.json does not point at the receipt")
    return errs


def check_9(root: Path):
    errs = []
    msg_path = root / "docs/evidence/live/messages-counter-2026-12-17/messages-counter-2026-12-17.json"
    if not msg_path.is_file():
        errs.append("missing messages-counter receipt")
    else:
        receipt = json.loads(msg_path.read_text(encoding="utf-8"))
        errs.extend(messages_receipt_errors(receipt))
        # Negative control: a zero-delta receipt must be rejected.
        mutated = json.loads(json.dumps(receipt))
        mutated["metrics"]["delta"] = {k: 0 for k in mutated.get("metrics", {}).get("delta", {})}
        mutated["metrics"]["assertion"]["delta_positive"] = True
        _need(errs, bool(messages_receipt_errors(mutated)), "mutation control: a zero-delta receipt still passes")
    errs.extend(deck_receipt_errors(root))
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.10 / .11 — console picker and walk improve
# ---------------------------------------------------------------------------


def prompt_errors(approvals: str, evidence: str, screens: dict):
    errs = []
    if "prompt_with_message" in approvals:
        errs.append("approvals.rs still calls window.prompt_with_message")
    if "is_gate_evidence_missing" in approvals or "GATE_EVIDENCE_MISSING_DETAIL" in approvals:
        errs.append("approvals.rs still carries the 422->prompt retry")
    if "evidence: GateEvidence" not in approvals:
        errs.append("run_destructive does not require GateEvidence at compile time")
    for token in ("EvidencePicker", "EvidenceDialog", "governed_asset", "baseline", "lean_proof", "evidence-waiver-reason", "evidence-dialog"):
        if token not in evidence:
            errs.append(f"evidence.rs lacks {token}")
    for name, text in screens.items():
        if "run_destructive(" not in text:
            errs.append(f"{name} does not call run_destructive")
        if "Evidence" not in text:
            errs.append(f"{name} does not use typed evidence")
    return errs


def check_10(root: Path):
    errs = []
    approvals = _read(root, "apps/web/src/approvals.rs")
    evidence = _read(root, "apps/web/src/evidence.rs")
    screen_names = [
        "boards.rs", "evals.rs", "halt.rs", "models.rs", "modes.rs", "operations.rs", "requirements.rs",
    ]
    screens = {n: _read(root, "apps/web/src/screens/" + n) for n in screen_names}
    errs.extend(prompt_errors(approvals, evidence, screens))
    calls = sum(t.count("run_destructive(") for t in screens.values())
    _need(errs, calls >= 10, f"expected all 9 destructive call sites plus operations to use run_destructive; found {calls}")
    destructive = _read(root, "apps/web/e2e/destructive.spec.ts")
    for title in (
        "attached governed-asset evidence reaches the gate with no browser prompt",
        "no evidence surfaces the server refusal verbatim with no retry and no gate",
        "the explicit waiver control sends one request with the audited non-empty reason",
        "a blank waiver reason is rejected client-side and never sent as a waiver",
        "the picker discovers and sends an approved baseline reference",
        "the picker discovers and sends a proven lean-proof reference",
    ):
        if title not in destructive:
            errs.append(f"destructive.spec.ts lacks test: {title}")
    helpers = _read(root, "apps/web/e2e/helpers.ts")
    _need(errs, "answerWaiverPrompt" in helpers and "confirmWithWaiver" in helpers, "e2e helpers lack the waiver negative control/confirmation helper")
    # Negative control: the baseline prompt bridge must be rejected.
    mutated = approvals + "\nfn old() { web_sys::window().unwrap().prompt_with_message(\"x\", \"y\"); }\n"
    _need(errs, bool(prompt_errors(mutated, evidence, screens)), "mutation control: a window.prompt bridge still passes")
    return errs


def walk_improve_errors(js: str, unit: str, spec: str):
    errs = []
    if 'hasAction("kata.list")' not in js:
        errs.append("improve.js does not gate on kata.list")
    if 'invoke("kata.list"' not in js:
        errs.append("improve.js does not invoke kata.list")
    if "improve-kata-list" not in js:
        errs.append("improve.js renders no improve-kata-list table")
    if "is not wired into this screen" in js:
        errs.append("improve.js still says kata.list is not wired")
    if "kata.list" not in unit:
        errs.append("improve.test.js lacks kata.list unit coverage")
    for title in (
        "kata.list renders selectable improvements and selecting a row loads it",
        "an empty kata.list renders the empty message",
        "a kata.list failure renders the problem panel",
        "without kata.list the improvements hint names the read",
    ):
        if title not in spec:
            errs.append(f"improve.spec.ts lacks test: {title}")
    if "kata.list" not in spec:
        errs.append("improve.spec.ts does not route kata.list")
    return errs


def check_11(root: Path):
    errs = []
    js = _read(root, "apps/walk/src/destinations/improve.js")
    unit = _read(root, "apps/walk/src/destinations/improve.test.js")
    spec = _read(root, "apps/walk/e2e/measure-operations-utilities/improve.spec.ts")
    errs.extend(walk_improve_errors(js, unit, spec))
    mutated = js.replace('invoke("kata.list"', 'invoke("kata.none"')
    _need(errs, bool(walk_improve_errors(mutated, unit, spec)), "mutation control: an unwired kata.list still passes")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.12 / .13 — failure surfacing and audit durability
# ---------------------------------------------------------------------------


def cockpit_eval_errors(cockpit: str, spec: str, runner: str, runner_test: str):
    errs = []
    if "The run was created, but starting it failed" not in cockpit and not re.search(r"runs\.start[\s\S]{0,600}ctx\.report", cockpit):
        errs.append("cockpit new_run does not report a runs.start refusal")
    if "let _ = ctx" in cockpit and "runs.start" in cockpit:
        errs.append("cockpit still discards a ctx.invoke error with let _ =")
    if "a refused run start is reported while the queued run still appears" not in spec:
        errs.append("cockpit.spec.ts lacks the refused run start test")
    if "let _ = conveyor_actions::board::events::append_raw_event" in runner:
        errs.append("eval_runner still discards append_raw_event")
    if "eval_result.recorded outbox" not in runner:
        errs.append("eval_runner does not name the outbox failure in a retryable failure")
    if "async fn an_outbox_failure_rolls_back_the_slot_and_returns_a_retryable_failure" not in runner_test:
        errs.append("eval_runner fault-injection test missing")
    return errs


def check_12(root: Path):
    errs = []
    cockpit = _read(root, "apps/web/src/screens/cockpit.rs")
    spec = _read(root, "apps/web/e2e/cockpit.spec.ts")
    runner = _read(root, "apps/server/src/eval_runner.rs")
    runner_test = _read(root, "apps/server/tests/eval_runner.rs")
    errs.extend(cockpit_eval_errors(cockpit, spec, runner, runner_test))
    mutated = runner.replace(
        "conveyor_actions::board::events::append_raw_event(",
        "let _ = conveyor_actions::board::events::append_raw_event(",
        1,
    )
    _need(errs, bool(cockpit_eval_errors(cockpit, spec, mutated, runner_test)), "mutation control: discarding the append error still passes")
    return errs


def audit_errors(eval_audit: str, prompt_audit: str, reconciler: str, worker: str, store_eval: str, store_prompt: str, eval_test: str, prompt_test: str):
    errs = []
    for name, text in (("eval_audit.rs", eval_audit), ("prompt_audit_run.rs", prompt_audit)):
        if "fold_recording" not in text:
            errs.append(f"{name} does not fold the recording error into the returned failure")
        if "recording failed" not in text:
            errs.append(f"{name} does not name the recording error")
        if "let _ = transition_audit_tx" in text or "let _ = store::eval::transition_audit_tx" in text:
            errs.append(f"{name} still discards the transition result")
        if "let _ = tx.commit()" in text:
            errs.append(f"{name} still discards the commit result")
    if "RECONCILED_REASON" not in reconciler or "reconciled: job gone" not in reconciler:
        errs.append("audit_reconciler does not name the reconciled reason")
    if "audit_reconciler::reconcile" not in worker:
        errs.append("worker does not run the audit reconciler")
    for name, text in (("store eval audits", store_eval), ("store prompt audit", store_prompt)):
        if "orphaned_running_audits_tx" not in text:
            errs.append(f"{name} lacks the orphaned running audit query")
    for name, text in (("eval_audit.rs tests", eval_test), ("prompt_audit_run.rs tests", prompt_test)):
        for fn in (
            "a_failure_recording_write_failure_is_surfaced",
            "orphaned_running_audits_are_reconciled_but_live_and_fresh_ones_are_untouched",
            "the_",
        ):
            if fn not in text:
                if fn == "the_":
                    continue
                errs.append(f"{name} lacks {fn}")
    return errs


def check_13(root: Path):
    errs = []
    eval_audit = _read(root, "apps/server/src/eval_audit.rs")
    prompt_audit = _read(root, "apps/server/src/prompt_audit_run.rs")
    reconciler = _read(root, "apps/server/src/audit_reconciler.rs")
    worker = _read(root, "apps/server/src/worker.rs")
    store_eval = _read(root, "crates/store/src/eval/audits.rs")
    store_prompt = _read(root, "crates/store/src/prompt_audit.rs")
    eval_test = _read(root, "apps/server/tests/eval_audit.rs")
    prompt_test = _read(root, "apps/server/tests/prompt_audit_run.rs")
    errs.extend(audit_errors(eval_audit, prompt_audit, reconciler, worker, store_eval, store_prompt, eval_test, prompt_test))
    _need(errs, "the_eval_audit_reconciler_never_crosses_tenants" in eval_test, "eval audit tenant-isolation reconciler test missing")
    _need(errs, "the_prompt_audit_reconciler_never_crosses_tenants" in prompt_test, "prompt audit tenant-isolation reconciler test missing")
    mutated_eval = eval_audit + "\nfn old(tx: T) { let _ = tx.commit(); }\n"
    _need(errs, bool(audit_errors(mutated_eval, prompt_audit, reconciler, worker, store_eval, store_prompt, eval_test, prompt_test)),
          "mutation control: a discarded audit commit still passes")
    return errs


# ---------------------------------------------------------------------------
# RUP-SHORTCUT.14 — animation theme applied and exposed
# ---------------------------------------------------------------------------


def theme_errors(produce: str, produce_test: str, actions: str, lock: dict):
    errs = []
    if "let _ = Theme::parse_with" in produce:
        errs.append("produce.rs still discards the parsed Theme")
    if "animation_theme_parts" not in produce:
        errs.append("produce.rs has no animation theme application helper")
    if "inject_head(&document, &theme_style)" not in produce and "inject_head(&document, &" not in produce:
        errs.append("animation frames do not receive the theme style")
    for fn in (
        "animation_theme_changes_rendered_pixels",
        "animation_theme_assets_render",
        "title_card_theme_rendering_is_unchanged",
        "animation_request_contract_exposes_theme_name_and_animation",
    ):
        if fn not in produce_test:
            errs.append(f"browser_produce.rs lacks {fn}")
    if "fn produce_video_exposes_theme_name_and_animation" not in actions:
        errs.append("actions media.rs lacks the ProduceVideoIn contract test")
    props = []
    try:
        props = list(lock["components"]["schemas"]["RecordAnimationRequest"]["properties"].keys())
    except Exception:
        errs.append("openapi.lock.json has no RecordAnimationRequest properties")
    if props and ("theme_name" not in props or "animation" not in props):
        errs.append("RecordAnimationRequest contract does not expose theme_name and animation")
    return errs


def check_14(root: Path):
    errs = []
    produce = _read(root, "apps/media/src/browser/produce.rs")
    produce_test = _read(root, "apps/media/tests/browser_produce.rs")
    actions = _read(root, "crates/actions/src/media.rs")
    lock = json.loads(_read(root, "apps/media/contract/video_production_service/openapi.lock.json"))
    errs.extend(theme_errors(produce, produce_test, actions, lock))
    struct = actions
    if "pub struct ProduceVideoIn" in struct:
        body = struct.split("pub struct ProduceVideoIn", 1)[1].split("\n}", 1)[0]
        _need(errs, "theme_name" in body and "animation" in body, "ProduceVideoIn does not expose theme_name and animation")
    else:
        errs.append("ProduceVideoIn struct not found in crates/actions/src/media.rs")
    mutated = produce.replace("animation_theme_parts", "let _ = Theme::parse_with")
    _need(errs, bool(theme_errors(mutated, produce_test, actions, lock)), "mutation control: the discarded-theme path still passes")
    return errs


CHECKS = {
    "RUP-SHORTCUT.1": check_1,
    "RUP-SHORTCUT.2": check_2,
    "RUP-SHORTCUT.3": check_3,
    "RUP-SHORTCUT.4": check_4,
    "RUP-SHORTCUT.5": check_5,
    "RUP-SHORTCUT.6": check_6,
    "RUP-SHORTCUT.7": check_7,
    "RUP-SHORTCUT.8": check_8,
    "RUP-SHORTCUT.9": check_9,
    "RUP-SHORTCUT.10": check_10,
    "RUP-SHORTCUT.11": check_11,
    "RUP-SHORTCUT.12": check_12,
    "RUP-SHORTCUT.13": check_13,
    "RUP-SHORTCUT.14": check_14,
}


def main(argv):
    if len(argv) < 2 or argv[1] not in CHECKS:
        print("usage: shortcut_rollup_checks.py RUP-SHORTCUT.<n> [root]", file=sys.stderr)
        return 2
    root = Path(argv[2]).resolve() if len(argv) > 2 else Path(__file__).resolve().parents[3]
    errs = CHECKS[argv[1]](root)
    if errs:
        for err in errs:
            print(f"FAIL {argv[1]}: {err}")
        return 1
    print(f"ok {argv[1]}: static checks and mutation control passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
