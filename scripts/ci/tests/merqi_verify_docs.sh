#!/usr/bin/env bash
# conveyor#3346 — merqi: missing acceptance verify docs, M5T.5 target and M5V receipt
# (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.1
#   bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.2
#   bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.3
#   bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.4
#   bash scripts/ci/tests/merqi_verify_docs.sh        # runs all four scenarios
#
# Reads committed source, docs, manifests and receipts only — no network, no clock, no database,
# no cargo compile, no browser.
#
# @verify=MVDOC.1 the M4.1/M4.2/M4.4 verify documents exist, are non-empty, have frontmatter and
#                 a Sources section, every repo-relative path they cite exists, and every live
#                 clause row is marked live-pending; M4.3's existing handover.md is present;
#                 negative fixtures (missing doc, empty doc, fake source path, live clause not
#                 marked live-pending) are refused.
# @verify=MVDOC.2 the M5A.3–.5, M5B and M5C verify documents named by the briefs exist, are
#                 non-empty, have frontmatter and a Sources section, every cited repo path
#                 exists, every doc is named by a Verify line in its brief, and every live clause
#                 row is marked live-pending; negative fixtures are refused.
# @verify=MVDOC.3 acceptance/programme/M5T.toml M5T.5 names an existing service_endpoint_*
#                 test target (the manifest uses service_endpoint_engine.rs for the brief's
#                 tool-call-to-tenant-URL/sealed-token/tenant-row-wins assertions), keeps the
#                 CI-evidence pin wiring (--ci-evidence-pin M5T --check-id M5T.5) and its filter;
#                 no stale `--test service_endpoint` remains; docs/plans/merqi/M5T/acceptance/website-review.md
#                 exists and states the read-only "no live website is modified, deployed or
#                 redesigned" rule with live clauses live-pending; negative fixtures (stale target,
#                 absent target, removed pin wiring, doc missing the rule) are refused for the
#                 intended reason.
# @verify=MVDOC.4 docs/evidence/rework/M5V.json records all ten M5V gate checks (M5V.1–M5V.10)
#                 at the receipt's snapshot (40-hex git_sha, path docs/design/data, generated_at),
#                 no pass without a real CI evidence pin (no fabricated pass or pin), failures are
#                 honest and the gate aggregate agrees, and any live clause is marked live-pending.
#                 docs/design/data/manifest.json is gitignored and CI-materialised: it is compared
#                 for corroboration only when present, and a design-pack refresh (new snapshot
#                 sha) never reds the receipt check; when the file is absent the receipt's own
#                 snapshot identity and the ten-check/truthfulness assertions still stand.
#                 Negative fixtures are refused for the intended reason.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import re
import sys
import tempfile
import tomllib
import traceback
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

PATH_PREFIXES = (
    "docs/",
    "crates/",
    "apps/",
    "acceptance/",
    "seed/",
    "migrations/",
    "scripts/",
)
INLINE_CODE = re.compile(r"`([^`\n]+)`")

DOCS_M4 = [
    ("docs/plans/merqi/M4/architecture-design.md", "M4.1"),
    ("docs/plans/merqi/M4/acceptance/campaign-run.md", "M4.2"),
    ("docs/plans/merqi/M4/acceptance/destinations.md", "M4.4"),
]
DOCS_OTHER = [
    ("docs/plans/merqi/M5A/acceptance/audio.md", "M5A.3", "docs/plans/merqi/M0/briefs/M5A-content-creation.md"),
    ("docs/plans/merqi/M5A/procedure-conversion.md", "M5A.4", "docs/plans/merqi/M0/briefs/M5A-content-creation.md"),
    ("docs/plans/merqi/M5A/acceptance/budget.md", "M5A.5", "docs/plans/merqi/M0/briefs/M5A-content-creation.md"),
    ("docs/plans/merqi/M5B/acceptance/qc.md", "M5B.1", "docs/plans/merqi/M0/briefs/M5B-content-analysis.md"),
    ("docs/plans/merqi/M5B/acceptance/performance.md", "M5B.3", "docs/plans/merqi/M0/briefs/M5B-content-analysis.md"),
    ("docs/plans/merqi/M5B/acceptance/research.md", "M5B.4", "docs/plans/merqi/M0/briefs/M5B-content-analysis.md"),
    ("docs/plans/merqi/M5B/procedure-conversion.md", "M5B.5", "docs/plans/merqi/M0/briefs/M5B-content-analysis.md"),
    ("docs/plans/merqi/M5C/acceptance/review-report.md", "M5C.1", "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md"),
    ("docs/plans/merqi/M5C/acceptance/redesign-spec.md", "M5C.2", "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md"),
    ("docs/plans/merqi/M5C/acceptance/cro-seo.md", "M5C.3", "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md"),
    ("docs/plans/merqi/M5C/procedure-conversion.md", "M5C.4", "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md"),
]
ALL_DOCS = [(rel, ident) for rel, ident in DOCS_M4] + [
    (rel, ident) for rel, ident, _brief in DOCS_OTHER
]
WEBSITE_REVIEW_REL = "docs/plans/merqi/M5T/acceptance/website-review.md"
ALLOWED_TARGETS = (
    "service_endpoint_registration",
    "service_endpoint_probe",
    "service_endpoint_engine",
    "service_endpoint_registry_v2",
)
M5V_GATE_CHECKS = [f"M5V.{i}" for i in range(1, 11)]


def read_text(rel):
    path = ROOT / rel
    try:
        return path.read_text(encoding="utf-8")
    except OSError:
        return None


def read_json(rel):
    text = read_text(rel)
    if text is None:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return None


def cited_repo_paths(text):
    paths = []
    for token in INLINE_CODE.findall(text or ""):
        for piece in re.split(r"[\s,]+", token.strip()):
            piece = piece.strip("\"'.,;:()[]")
            if not piece.startswith(PATH_PREFIXES):
                continue
            base = piece.split("::", 1)[0]
            base = re.sub(r":\d+(?:-\d+)?$", "", base)
            if base:
                paths.append(base)
    return paths


def path_problems(rel_paths):
    problems = []
    for rel in sorted(set(rel_paths)):
        if "*" in rel or "?" in rel:
            if not list(ROOT.glob(rel)):
                problems.append(f"cited glob matches nothing: {rel}")
            continue
        candidate = (ROOT / rel).resolve()
        try:
            candidate.relative_to(ROOT.resolve())
        except ValueError:
            problems.append(f"cited path escapes the repository: {rel}")
            continue
        if not candidate.exists():
            problems.append(f"cited path does not exist: {rel}")
    return problems


def live_clause_problems(text, rel):
    problems = []
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if line.startswith("## ") and "live clauses" in line.lower():
            start = index
            break
    if start is None:
        return [f"{rel}: missing `## Live clauses` section"]
    section = []
    for line in lines[start + 1 :]:
        if line.startswith("## "):
            break
        if line.strip():
            section.append(line.strip())
    if not section:
        problems.append(f"{rel}: the Live clauses section is empty")
    data_rows = 0
    for line in section:
        if re.match(r"^\|\s*:?-{2,}", line):
            continue
        if re.match(r"^\|\s*Clause\s*\|\s*State\s*\|\s*$", line, re.IGNORECASE):
            continue
        if "live-pending" in line.lower():
            if line.startswith("|") or line.startswith("-") or line.startswith("*"):
                data_rows += 1
            continue
        problems.append(f"{rel}: live clause line is not marked live-pending: {line[:120]}")
    if data_rows == 0:
        problems.append(f"{rel}: no live clause row carries live-pending")
    if "live-pending" not in text.lower():
        problems.append(f"{rel}: document carries no live-pending marker")
    return problems


def doc_problems(root, rel, text, expected_id):
    # `root` is kept for signature clarity; the pure checks read the passed text.
    problems = []
    if text is None:
        return [f"{rel}: missing"]
    nonblank = [line for line in text.splitlines() if line.strip()]
    if len(nonblank) < 8:
        problems.append(f"{rel}: empty or too short ({len(nonblank)} non-blank lines)")
    if not text.startswith("---\n") or text.find("\n---\n", 4) < 0:
        problems.append(f"{rel}: frontmatter is missing")
    if not re.search(r"^#\s+\S", text, re.MULTILINE):
        problems.append(f"{rel}: no level-1 heading")
    if not re.search(r"^##\s+Sources\s*$", text, re.MULTILINE):
        problems.append(f"{rel}: no `## Sources` section")
    if expected_id and expected_id not in text:
        problems.append(f"{rel}: does not name its scenario id {expected_id}")
    paths = cited_repo_paths(text)
    if len(set(paths)) < 3:
        problems.append(f"{rel}: names fewer than three existing repository sources")
    problems.extend(path_problems(paths))
    problems.extend(live_clause_problems(text, rel))
    return problems


def validate_doc_set(docs):
    errs = []
    for rel, ident in docs:
        errs.extend(doc_problems(ROOT, rel, read_text(rel), ident))
    return errs


def expect_refused(name, problems, refused, needle):
    """A negative fixture must fail, and fail for the intended check named by `needle`."""
    if not problems:
        raise AssertionError(f"negative fixture {name!r} was not refused")
    if not any(needle in problem for problem in problems):
        raise AssertionError(
            f"negative fixture {name!r} was refused for the wrong reason: wanted {needle!r}, "
            f"got {problems!r}"
        )
    refused.append(name)


def check_mvdoc1():
    errs = validate_doc_set(DOCS_M4)
    handover = "docs/plans/merqi/M4/acceptance/handover.md"
    if read_text(handover) is None:
        errs.append(f"{handover}: M4.3 handover evidence is missing")
    base = read_text(DOCS_M4[0][0])
    if base is None:
        print("FAIL: MVDOC.1 required M4 verify documents are missing")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    refused = []
    expect_refused(
        "missing doc",
        doc_problems(ROOT, "docs/plans/merqi/M4/acceptance/campaign-run.md", None, "M4.2"),
        refused,
        "missing",
    )
    expect_refused(
        "empty doc",
        doc_problems(ROOT, DOCS_M4[1][0], "", "M4.2"),
        refused,
        "empty or too short",
    )
    fake = base + "\n\n`crates/actions/src/__missing_fixture__.rs`\n"
    expect_refused(
        "fake source path",
        doc_problems(ROOT, DOCS_M4[0][0], fake, "M4.1"),
        refused,
        "cited path does not exist",
    )
    bad_live = read_text(DOCS_M4[0][0]).replace("| live-pending |", "| verified |", 1)
    expect_refused(
        "live clause not live-pending",
        doc_problems(ROOT, DOCS_M4[0][0], bad_live, "M4.1"),
        refused,
        "not marked live-pending",
    )
    if errs:
        print("FAIL: MVDOC.1 M4 verify documents, sources and live-pending clauses failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: MVDOC.1 M4.1/M4.2/M4.4 verify documents exist, cite existing sources and mark "
        f"their live clauses live-pending; M4.3 handover present; {len(refused)} negative fixtures refused"
    )


def check_mvdoc2():
    errs = validate_doc_set([(rel, ident) for rel, ident, _brief in DOCS_OTHER])
    for rel, _ident, brief in DOCS_OTHER:
        brief_text = read_text(brief)
        if brief_text is None:
            errs.append(f"{brief}: brief is missing")
            continue
        verify_lines = [line for line in brief_text.splitlines() if line.startswith("Verify:")]
        if not any(rel in line for line in verify_lines):
            errs.append(f"{rel}: not named by a Verify line in {brief}")
    base = read_text(DOCS_OTHER[0][0])
    if base is None:
        print("FAIL: MVDOC.2 required M5A/M5B/M5C verify documents are missing")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    refused = []
    expect_refused(
        "missing doc",
        doc_problems(ROOT, DOCS_OTHER[0][0], None, "M5A.3"),
        refused,
        "missing",
    )
    expect_refused(
        "empty doc",
        doc_problems(ROOT, DOCS_OTHER[1][0], "", "M5A.4"),
        refused,
        "empty or too short",
    )
    fake = base + "\n\n`crates/actions/src/__missing_fixture__.rs`\n"
    expect_refused(
        "fake source path",
        doc_problems(ROOT, DOCS_OTHER[0][0], fake, "M5A.3"),
        refused,
        "cited path does not exist",
    )
    bad_live = base.replace("| live-pending |", "| verified |", 1)
    expect_refused(
        "live clause not live-pending",
        doc_problems(ROOT, DOCS_OTHER[0][0], bad_live, "M5A.3"),
        refused,
        "not marked live-pending",
    )
    if errs:
        print("FAIL: MVDOC.2 M5A/M5B/M5C verify documents, sources and live-pending clauses failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: MVDOC.2 all {len(DOCS_OTHER)} M5A/M5B/M5C verify documents exist, are named by their "
        f"briefs' Verify lines, cite existing sources and mark live clauses live-pending; "
        f"{len(refused)} negative fixtures refused"
    )


def m5t5_problems(root, command, description, website_text):
    errs = []
    targets = re.findall(r"--test\s+([A-Za-z0-9_.-]+)", command or "")
    if not targets:
        errs.append("M5T.5 command names no --test target")
    for target in targets:
        if target not in ALLOWED_TARGETS:
            errs.append(f"M5T.5 --test target {target!r} is not one of {ALLOWED_TARGETS}")
        elif not (root / "crates" / "actions" / "tests" / f"{target}.rs").is_file():
            errs.append(f"crates/actions/tests/{target}.rs is missing")
        if f"crates/actions/tests/{target}.rs" not in (command or ""):
            errs.append(f"M5T.5 command does not filter {target}.rs")
        if f"crates/actions/tests/{target}.rs" not in (description or ""):
            errs.append(f"M5T.5 description does not name crates/actions/tests/{target}.rs")
    if re.search(r"--test\s+service_endpoint(?=\s|$)", command or ""):
        errs.append("M5T.5 still runs the absent `--test service_endpoint` target")
    if "--ci-evidence-pin M5T" not in (command or ""):
        errs.append("M5T.5 lost its --ci-evidence-pin M5T wiring")
    if "--check-id M5T.5" not in (command or ""):
        errs.append("M5T.5 lost its --check-id M5T.5 wiring")
    doc_errs = doc_problems(root, WEBSITE_REVIEW_REL, website_text, "M5T.7")
    errs.extend(doc_errs)
    low = re.sub(r"\s+", " ", (website_text or "").lower())
    if "no live website" not in low:
        errs.append(f"{WEBSITE_REVIEW_REL}: does not state the `no live website` rule")
    if "no live website is modified, deployed or redesigned" not in low:
        errs.append(
            f"{WEBSITE_REVIEW_REL}: does not state the read-only `no live website is modified, deployed or redesigned` rule"
        )
    if "read-only" not in low:
        errs.append(f"{WEBSITE_REVIEW_REL}: does not name the read-only boundary")
    return errs


def check_mvdoc3():
    try:
        manifest = tomllib.loads(read_text("acceptance/programme/M5T.toml") or "")
    except tomllib.TOMLDecodeError as error:
        print(f"FAIL: MVDOC.3 acceptance/programme/M5T.toml is not TOML: {error}")
        raise SystemExit(1)
    rows = {str(row.get("id")): row for row in manifest.get("check", [])}
    gate_checks = manifest.get("project", {}).get("gate_checks") or []
    errs = []
    for ident in ("M5T.5", "M5T.7"):
        if ident not in gate_checks:
            errs.append(f"M5T.toml gate_checks no longer names {ident}")
    row = rows.get("M5T.5")
    website_rel = WEBSITE_REVIEW_REL
    if row is None:
        errs.append("M5T.5 check is absent from acceptance/programme/M5T.toml")
        command = ""
        description = ""
    else:
        command = str(row.get("command") or "")
        description = str(row.get("description") or "")
    website_text = read_text(website_rel)
    errs.extend(m5t5_problems(ROOT, command, description, website_text))
    refused = []
    if row is not None and website_text is not None:
        stale = command.replace("--test service_endpoint_engine", "--test service_endpoint")
        expect_refused(
            "stale --test service_endpoint",
            m5t5_problems(ROOT, stale, description, website_text),
            refused,
            "still runs the absent `--test service_endpoint` target",
        )
        missing = command.replace("service_endpoint_engine", "service_endpoint_missing")
        expect_refused(
            "absent target",
            m5t5_problems(ROOT, missing, description, website_text),
            refused,
            "is not one of",
        )
        unpinned = command.replace("--ci-evidence-pin M5T ", "")
        expect_refused(
            "pin wiring removed",
            m5t5_problems(ROOT, unpinned, description, website_text),
            refused,
            "lost its --ci-evidence-pin M5T wiring",
        )
        bad_website = website_text.replace(
            "no live website is modified, deployed or redesigned", "the live website is updated"
        )
        expect_refused(
            "website-review doc missing rule",
            m5t5_problems(ROOT, command, description, bad_website),
            refused,
            "does not state",
        )
    if errs:
        print("FAIL: MVDOC.3 M5T.5 target/website-review acceptance failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    targets = sorted(set(re.findall(r"--test\s+([A-Za-z0-9_.-]+)", command)))
    print(
        f"ok: MVDOC.3 M5T.5 runs existing target {', '.join(targets)} with CI-evidence pin wiring; "
        f"website-review.md states the read-only `no live website` rule with live clauses live-pending; "
        f"{len(refused)} negative fixtures refused"
    )


STALE_PIN_RE = re.compile(
    r"the CI evidence pin's head ([0-9a-f]{40}) is not the merge SHA ([0-9a-f]{40}): "
    r"CI evidence at another commit does not prove this snapshot"
)


def stale_pin_reason(root, detail, receipt_sha):
    """Whether a failed row states verify-project's stale-pin refusal, and states it truly.

    The sentence alone proves nothing: the head it names must be the commit of the project's own
    CI evidence pin, the merge SHA must be the receipt's snapshot, and the two must differ.
    """
    found = STALE_PIN_RE.search(detail)
    if not found:
        return False
    try:
        pin = json.loads(
            (Path(root) / "docs/evidence/rework/M5V/ci-evidence.json").read_text(encoding="utf-8")
        )
    except (OSError, ValueError):
        return False
    head, merge = found.groups()
    return (
        isinstance(pin, dict)
        and head == pin.get("commit")
        and merge == receipt_sha
        and head != merge
    )


def m5v_receipt_problems(root, receipt, snapshot, gate_checks):
    errs = []
    if not isinstance(receipt, dict):
        return ["docs/evidence/rework/M5V.json is missing or not a JSON object"]
    if receipt.get("schema") != "project-acceptance/v1":
        errs.append(f"receipt schema is {receipt.get('schema')!r}, not project-acceptance/v1")
    if receipt.get("project") != "M5V":
        errs.append(f"receipt project is {receipt.get('project')!r}, not M5V")
    if receipt.get("manifest") != "acceptance/programme/M5V.toml":
        errs.append(f"receipt manifest is {receipt.get('manifest')!r}")
    if gate_checks != M5V_GATE_CHECKS:
        errs.append(f"M5V gate_checks are {gate_checks!r}, not M5V.1..M5V.10")
    got_snapshot = receipt.get("snapshot") if isinstance(receipt.get("snapshot"), dict) else {}
    receipt_sha = got_snapshot.get("git_sha")
    receipt_at = got_snapshot.get("generated_at")
    if not (isinstance(receipt_sha, str) and re.fullmatch(r"[0-9a-f]{40}", receipt_sha)):
        errs.append(f"receipt snapshot git_sha {receipt_sha!r} is not a 40-hex sha")
    if not (isinstance(receipt_at, str) and receipt_at.strip()):
        errs.append("receipt snapshot generated_at is missing")
    if got_snapshot.get("path") != "docs/design/data":
        errs.append(f"receipt snapshot path {got_snapshot.get('path')!r} is not 'docs/design/data'")
    # docs/design/data is gitignored and CI-materialised. Compare only when present: a
    # design-pack refresh (a different manifest sha) must not red a committed receipt recorded
    # at its own snapshot. When the materialised manifest carries the same sha, generated_at
    # must agree as corroboration.
    if isinstance(snapshot, dict):
        manifest_sha = snapshot.get("git_sha")
        manifest_at = snapshot.get("generated_at")
        if isinstance(manifest_sha, str) and re.fullmatch(r"[0-9a-f]{40}", manifest_sha):
            if manifest_sha == receipt_sha and manifest_at and receipt_at != manifest_at:
                errs.append(
                    f"receipt snapshot generated_at {receipt_at!r} disagrees with the "
                    f"materialised snapshot generated_at {manifest_at!r} for sha {manifest_sha}"
                )
    checks = receipt.get("checks")
    if not isinstance(checks, list):
        return errs + ["receipt checks is not a list"]
    by_id = {}
    for row in checks:
        if isinstance(row, dict) and row.get("id") is not None:
            by_id.setdefault(str(row["id"]), []).append(row)
    failed_gate_ids = []
    passed_gate_ids = []
    for ident in gate_checks:
        rows = by_id.get(ident, [])
        if len(rows) != 1:
            errs.append(f"receipt records {len(rows)} rows for gate check {ident} (expected 1)")
            continue
        row = rows[0]
        result = row.get("result")
        if result not in ("pass", "fail"):
            errs.append(f"{ident}: unexpected result {result!r}")
            continue
        command = str(row.get("command") or "")
        detail = str(row.get("detail") or "").strip()
        pins = []
        if isinstance(row.get("ci_evidence_pin"), dict):
            pins.append(row["ci_evidence_pin"])
        if isinstance(row.get("ci_evidence_pins"), list):
            pins.extend(p for p in row["ci_evidence_pins"] if isinstance(p, dict))
        if result == "pass":
            passed_gate_ids.append(ident)
            if row.get("exit") != 0 and not pins:
                errs.append(f"{ident}: pass is not backed by exit 0 or a CI evidence pin")
            for pin in pins:
                pin_path = pin.get("path")
                if not isinstance(pin_path, str) or not pin_path:
                    errs.append(f"{ident}: CI evidence pin names no path")
                else:
                    candidate = (root / pin_path).resolve()
                    try:
                        candidate.relative_to(root.resolve())
                    except ValueError:
                        errs.append(f"{ident}: CI evidence pin path escapes the repository: {pin_path}")
                    else:
                        if not candidate.is_file():
                            errs.append(f"{ident}: CI evidence pin path does not exist: {pin_path}")
        else:
            failed_gate_ids.append(ident)
            if not detail:
                errs.append(f"{ident}: failed check has an empty detail")
            if "exit" in row and row.get("exit") == 0:
                errs.append(f"{ident}: failed check records exit 0")
            if "--ci-evidence-pin" in command and not pins:
                # Honest unpinned failure: the detail must say why it did not execute.
                low = detail.lower()
                if not any(
                    phrase in low
                    for phrase in ("not executed", "no ci evidence pin", "live-pending")
                ) and not stale_pin_reason(root, detail, receipt_sha):
                    errs.append(
                        f"{ident}: unpinned failure does not record why it could not run"
                    )
        blob = f"{row.get('description') or ''} {detail}"
        if re.search(r"\blive\b", blob, re.IGNORECASE) and "live-pending" not in blob.lower():
            errs.append(f"{ident}: a live clause is not marked live-pending")
    pin_file = root / "docs/evidence/rework/M5V/ci-evidence.json"
    if passed_gate_ids and not pin_file.is_file():
        errs.append(
            "receipt records pass(es) with no CI evidence pin file at "
            "docs/evidence/rework/M5V/ci-evidence.json"
        )
    gate_rows = by_id.get("gate", [])
    if len(gate_rows) != 1:
        errs.append(f"receipt records {len(gate_rows)} gate aggregate rows (expected 1)")
    else:
        expected_gate = "pass" if not failed_gate_ids else "fail"
        if gate_rows[0].get("result") != expected_gate:
            errs.append(
                f"gate aggregate result {gate_rows[0].get('result')!r} disagrees with "
                f"failed gate checks ({expected_gate!r} expected)"
            )
    failures = receipt.get("failures") if isinstance(receipt.get("failures"), list) else []
    for ident in failed_gate_ids:
        if not any(str(item).startswith(f"{ident} ") or str(item).startswith(f"{ident}(") or ident in str(item) for item in failures):
            errs.append(f"{ident}: failed gate check is absent from the receipt failures list")
    verdict = receipt.get("verdict")
    if failed_gate_ids and verdict != "red":
        errs.append(f"receipt verdict is {verdict!r} while gate checks failed")
    if not failed_gate_ids and verdict == "red" and not failures:
        errs.append("receipt verdict is red with no failures")
    return errs


def check_mvdoc4():
    receipt = read_json("docs/evidence/rework/M5V.json")
    # docs/design/data is gitignored and CI-materialised: absent is valid; present corroborates.
    snapshot = read_json("docs/design/data/manifest.json")
    try:
        m5v_manifest = tomllib.loads(read_text("acceptance/programme/M5V.toml") or "")
    except tomllib.TOMLDecodeError as error:
        print(f"FAIL: MVDOC.4 acceptance/programme/M5V.toml is not TOML: {error}")
        raise SystemExit(1)
    gate_checks = m5v_manifest.get("project", {}).get("gate_checks") or []
    errs = m5v_receipt_problems(ROOT, receipt, snapshot, gate_checks)
    for rel, ident in ALL_DOCS:
        errs.extend(doc_problems(ROOT, rel, read_text(rel), ident))
    errs.extend(doc_problems(ROOT, WEBSITE_REVIEW_REL, read_text(WEBSITE_REVIEW_REL), "M5T.7"))
    refused = []
    if isinstance(receipt, dict):
        # A design-pack refresh to a different valid snapshot sha is tolerated.
        # A stale-pin reason names the snapshot it was refused for, so it moves with the sha.
        refreshed = copy.deepcopy(receipt)
        refreshed["snapshot"]["git_sha"] = "b" * 40
        for row in refreshed["checks"]:
            if isinstance(row.get("detail"), str):
                row["detail"] = row["detail"].replace(
                    f"is not the merge SHA {receipt['snapshot']['git_sha']}",
                    f"is not the merge SHA {'b' * 40}",
                )
        refreshed_problems = m5v_receipt_problems(ROOT, refreshed, snapshot, gate_checks)
        if refreshed_problems:
            errs.append(
                "a design-pack refresh (valid different snapshot git_sha) should be accepted: "
                + "; ".join(refreshed_problems)
            )
        # A fresh checkout without the gitignored design pack still validates the receipt's own
        # snapshot identity and the ten-check/truthfulness assertions.
        absent_problems = m5v_receipt_problems(ROOT, receipt, None, gate_checks)
        if absent_problems:
            errs.append(
                "absent docs/design/data/manifest.json should be accepted from the receipt's "
                "recorded snapshot: " + "; ".join(absent_problems)
            )
        bad = copy.deepcopy(receipt)
        bad["checks"] = [c for c in bad.get("checks", []) if c.get("id") != "M5V.10"]
        bad["failures"] = [f for f in bad.get("failures", []) if "M5V.10" not in str(f)]
        expect_refused(
            "missing gate check",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "gate check M5V.10",
        )
        bad = copy.deepcopy(receipt)
        bad["snapshot"]["git_sha"] = "not-a-40-hex-sha"
        expect_refused(
            "invalid snapshot git_sha",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "is not a 40-hex sha",
        )
        bad = copy.deepcopy(receipt)
        row = next(c for c in bad["checks"] if c.get("id") == "M5V.1")
        row["result"] = "pass"
        expect_refused(
            "fabricated pass",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "pass is not backed by exit 0 or a CI evidence pin",
        )
        bad = copy.deepcopy(receipt)
        row = next(c for c in bad["checks"] if c.get("id") == "M5V.1")
        row["result"] = "pass"
        row["exit"] = 0
        row["ci_evidence_pin"] = {"path": "docs/evidence/rework/M5V/ci-evidence-missing.json"}
        expect_refused(
            "fabricated pin",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "CI evidence pin path does not exist",
        )
        bad = copy.deepcopy(receipt)
        row = next(c for c in bad["checks"] if c.get("id") == "M5V.2")
        row["detail"] = ""
        expect_refused(
            "empty failure detail",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "empty detail",
        )
        # The stale-pin reason is accepted on its facts, never on its wording.
        pin_doc = read_json("docs/evidence/rework/M5V/ci-evidence.json")
        pin_sha = pin_doc.get("commit") if isinstance(pin_doc, dict) else None
        own_sha = receipt["snapshot"]["git_sha"]

        def stale_row(detail, snapshot_sha=own_sha):
            changed = copy.deepcopy(receipt)
            changed["snapshot"]["git_sha"] = snapshot_sha
            target = next(c for c in changed["checks"] if c.get("id") == "M5V.2")
            target.update({"result": "fail", "exit": 1, "detail": detail})
            target.pop("ci_evidence_pin", None)
            target.pop("ci_evidence_pins", None)
            return [
                problem
                for problem in m5v_receipt_problems(ROOT, changed, snapshot, gate_checks)
                if problem.startswith("M5V.2: unpinned failure")
            ]

        def stale_text(head, merge):
            return (
                f"exit 1: the CI evidence pin's head {head} is not the merge SHA {merge}: "
                "CI evidence at another commit does not prove this snapshot"
            )

        if pin_sha != own_sha and stale_row(stale_text(pin_sha, own_sha)):
            errs.append("a truthful stale-pin reason should be accepted")
        for name, detail, sha in (
            ("stale pin without the refusal", "exit 1: stale pin", own_sha),
            (
                "stale pin naming a head the pin does not have",
                stale_text("c" * 40, own_sha),
                own_sha,
            ),
            ("stale pin naming another snapshot", stale_text(pin_sha, "c" * 40), own_sha),
            ("a pin at the receipt's own commit", stale_text(pin_sha, pin_sha), pin_sha),
        ):
            expect_refused(
                name, stale_row(detail, sha), refused, "does not record why it could not run"
            )
        bad = copy.deepcopy(receipt)
        bad["verdict"] = "green"
        expect_refused(
            "green verdict with failures",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "verdict is 'green'",
        )
        bad = copy.deepcopy(receipt)
        row = next(c for c in bad["checks"] if c.get("id") == "M5V.3")
        row["description"] = "the live preview renders"
        expect_refused(
            "live clause not marked live-pending",
            m5v_receipt_problems(ROOT, bad, snapshot, gate_checks),
            refused,
            "live clause is not marked live-pending",
        )
        # A receipt that claims a pass with no CI pin file must be refused. The branch records
        # the real docs/evidence/rework/M5V/ci-evidence.json pin, so this arm runs against an
        # empty root that holds no pin file: the refusal reason is unchanged.
        bad = copy.deepcopy(receipt)
        row = next(c for c in bad["checks"] if c.get("id") == "M5V.4")
        row["result"] = "pass"
        row["exit"] = 0
        row["detail"] = "exit 0"
        with tempfile.TemporaryDirectory(prefix="mvdoc4-nopin-") as tmp:
            expect_refused(
                "pass with no CI pin file",
                m5v_receipt_problems(Path(tmp), bad, snapshot, gate_checks),
                refused,
                "no CI evidence pin file",
            )
    base_doc = read_text(ALL_DOCS[0][0])
    if base_doc is not None:
        expect_refused(
            "doc live clause not live-pending",
            doc_problems(
                ROOT,
                ALL_DOCS[0][0],
                base_doc.replace("| live-pending |", "| verified |", 1),
                ALL_DOCS[0][1],
            ),
            refused,
            "not marked live-pending",
        )
    if errs:
        print("FAIL: MVDOC.4 M5V receipt ten checks/snapshot/truthful live-pending failed")
        for err in errs:
            print(f"  - {err}", file=sys.stderr)
        raise SystemExit(1)
    results = {c["id"]: c["result"] for c in receipt["checks"] if c.get("id") in M5V_GATE_CHECKS}
    passed = sum(1 for value in results.values() if value == "pass")
    receipt_sha = receipt["snapshot"]["git_sha"]
    manifest_sha = snapshot.get("git_sha") if isinstance(snapshot, dict) else None
    if manifest_sha == receipt_sha:
        snapshot_note = f"receipt snapshot {receipt_sha} matching materialised docs/design/data"
    elif manifest_sha:
        snapshot_note = (
            f"receipt snapshot {receipt_sha}; materialised pack now at {manifest_sha} "
            "(design-pack refresh tolerated)"
        )
    else:
        snapshot_note = (
            f"receipt snapshot {receipt_sha}; docs/design/data/manifest.json absent, "
            "receipt snapshot identity checked"
        )
    print(
        f"ok: MVDOC.4 docs/evidence/rework/M5V.json records all ten M5V gate checks at "
        f"{snapshot_note} ({passed} pass, {len(results) - passed} honest fail), no fabricated "
        f"pass or pin, live clauses live-pending; {len(refused)} negative fixtures refused for "
        "the intended reasons"
    )


def dispatch():
    if TAG == "MVDOC.1":
        check_mvdoc1()
    elif TAG == "MVDOC.2":
        check_mvdoc2()
    elif TAG == "MVDOC.3":
        check_mvdoc3()
    elif TAG == "MVDOC.4":
        check_mvdoc4()
    else:
        print(f"unknown scenario {TAG!r}", file=sys.stderr)
        raise SystemExit(2)


try:
    dispatch()
except SystemExit:
    raise
except AssertionError as error:
    print(f"FAIL: {TAG} {error}")
    raise SystemExit(1)
except Exception as error:  # defensive: a harness crash still prints the FAIL contract line
    print(f"FAIL: {TAG} harness error: {error}")
    traceback.print_exc(file=sys.stderr)
    raise SystemExit(1)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  MVDOC.1 | MVDOC.2 | MVDOC.3 | MVDOC.4) run_check "$scenario" ;;
  "")
    run_check MVDOC.1
    run_check MVDOC.2
    run_check MVDOC.3
    run_check MVDOC.4
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_verify_docs.sh MVDOC.1|MVDOC.2|MVDOC.3|MVDOC.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
