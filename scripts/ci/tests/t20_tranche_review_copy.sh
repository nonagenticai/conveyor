#!/usr/bin/env bash
# T20 (#3193) — U6's tranche-review copy of T12's re-run: the accountable seat per benefit in the
# tranche-review record and the T20 pack.
#
#   @verify=T20TRC.1 — the T12 re-run receipt and the copy name B-LOOP and B-LOOP-SOLE with their
#                      accountable seats and resolutions, cite the executed test command, CI run
#                      id and head SHA, and state the live half was not exercised (owner ruling
#                      2026-11-24) with the benefit unmeasured.
#   @verify=T20TRC.2 — the T20 pack rows cite the tranche-review copy receipt and the T12 re-run
#                      test result; no "tranche-review copy to record" or "U6's tranche-review
#                      copy ... is missing" wording remains; the live-half caveat and the
#                      unmeasured benefit are stated.
#   @verify=T20TRC.3 — the live read-back shows the published tranche-review document with its
#                      id, category, T20 membership and the B-LOOP/B-LOOP-SOLE accountable-seat
#                      table, the T20 evidence cites that document id, and no tranche decision or
#                      owner approval is written on a person's behalf (the 2026-11-30 row is
#                      unchanged).
#
# Offline: reads the committed receipt, copy, pack rows and the captured live read-backs under
# docs/evidence/t20/tranche-review/. No network, database, browser or cargo runs here.
#
# Usage: bash scripts/ci/tests/t20_tranche_review_copy.sh <T20TRC.1|T20TRC.2|T20TRC.3>
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

only="${1:-}"
fail=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

EV=docs/evidence/t20/tranche-review
COPY="$EV/tranche-review-copy.md"
RECEIPT="$EV/t12-rerun-receipt.json"
CI_EVIDENCE="$EV/ci-run-50740124212.json"
LIVE="$EV/live"
DOC_ID="01a29783-8ccc-722c-acdf-0780c3a02efe"
GATE_ID="01a29783-daca-7f58-8443-c2f6a30c669a"
RUN_ID="50740124212"
HEAD_SHA="ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42"
T12="docs/plans/T12/evidence.md"
LOOP="apps/server/tests/organisation_loop.rs"

have() { # file literal
  grep -Fq -- "$2" "$1" || { bad "$1 lacks: $2"; return 1; }
  return 0
}

# ── T20TRC.1 — the T12 re-run copy at the head ──────────────────────────────────────────────
trc1() {
  local f=0
  [ -s "$COPY" ] || { bad "T20TRC.1 missing $COPY"; f=1; }
  [ -s "$RECEIPT" ] || { bad "T20TRC.1 missing $RECEIPT"; f=1; }
  [ -s "$CI_EVIDENCE" ] || { bad "T20TRC.1 missing $CI_EVIDENCE"; f=1; }

  # The T12 re-run section and the two organisation-loop acceptance tests still exist at the head.
  if [ -f "$T12" ]; then
    grep -q 'B-LOOP' "$T12" && grep -q 'dev:alice' "$T12" && grep -q 'B-LOOP-SOLE' "$T12" \
      && grep -q '`chain`, depth 0' "$T12" \
      || { bad "T20TRC.1 $T12 no longer carries the T20 re-run accountable-seat rows"; f=1; }
  else
    bad "T20TRC.1 missing $T12"; f=1
  fi
  if [ -f "$LOOP" ]; then
    grep -q 'fn architecture_and_benefits_acceptance(' "$LOOP" \
      && grep -q 'fn architecture_and_benefits_acceptance_one_human(' "$LOOP" \
      || { bad "T20TRC.1 $LOOP lacks one of the two T12 acceptance tests"; f=1; }
  else
    bad "T20TRC.1 missing $LOOP"; f=1
  fi

  if [ -s "$COPY" ]; then
    have "$COPY" "B-LOOP" || f=1
    have "$COPY" "dev:alice" || f=1
    have "$COPY" "raci" || f=1
    have "$COPY" "B-LOOP-SOLE" || f=1
    have "$COPY" "chain" || f=1
    have "$COPY" "depth 0" || f=1
    have "$COPY" "sole human's change-chain seat" || f=1
    have "$COPY" "architecture_and_benefits_acceptance" || f=1
    have "$COPY" "architecture_and_benefits_acceptance_one_human" || f=1
    have "$COPY" "nextest run" || f=1
    have "$COPY" "$RUN_ID" || f=1
    have "$COPY" "$HEAD_SHA" || f=1
    have "$COPY" "live half" || f=1
    have "$COPY" "not exercised" || f=1
    have "$COPY" "owner ruling 2026-11-24" || f=1
    have "$COPY" "unmeasured" || f=1
    have "$COPY" "B7" || f=1
  fi

  python3 -I - "$RECEIPT" "$CI_EVIDENCE" "$RUN_ID" "$HEAD_SHA" "$DOC_ID" <<'PY' || f=1
import json
import pathlib
import sys

receipt_path, ci_path, run_id, head_sha, doc_id = sys.argv[1:6]
fails = []


def check(condition, message):
    if not condition:
        fails.append(message)


try:
    r = json.loads(pathlib.Path(receipt_path).read_text(encoding="utf-8"))
except Exception as exc:  # noqa: BLE001
    fails.append(f"receipt does not parse: {exc}")
    r = {}

check(r.get("schema") == "t20-tranche-review-copy-receipt/v1", "receipt schema")
check(r.get("issue") == 3193 and r.get("project") == "T20" and r.get("unit") == "U6", "receipt identity")
t12 = r.get("t12_rerun") or {}
tests = {t.get("name"): t for t in (t12.get("tests") or []) if isinstance(t, dict)}
for name in ("architecture_and_benefits_acceptance", "architecture_and_benefits_acceptance_one_human"):
    check(name in tests and tests[name].get("result") == "passed", f"receipt test {name} passed")
    check(str(tests.get(name, {}).get("target", "")).startswith("apps/server/tests/organisation_loop.rs::"),
          f"receipt test {name} target")
check(int(t12.get("run_id") or 0) == int(run_id), "receipt run id")
check(t12.get("head_sha") == head_sha, "receipt head sha")
check(t12.get("conclusion") == "success", "receipt conclusion")
check("nextest run" in str(t12.get("command") or ""), "receipt executed command")
lines = t12.get("pass_lines") or []
check(len(lines) == 2, "receipt carries two pass lines")
for name, line in zip(("architecture_and_benefits_acceptance_one_human",
                       "architecture_and_benefits_acceptance"), lines):
    check(str(line).lstrip().startswith("PASS") and f"conveyor-server::organisation_loop {name}" in str(line),
          f"receipt pass line for {name}")

benefits = {b.get("benefit"): b for b in (r.get("benefits") or []) if isinstance(b, dict)}
bl = benefits.get("B-LOOP") or {}
check(bl.get("resolution") == "raci" and "dev:alice" in str(bl.get("accountable_seat", "")),
      "B-LOOP raci seat held by dev:alice")
bs = benefits.get("B-LOOP-SOLE") or {}
check(bs.get("resolution") == "chain" and bs.get("depth") == 0
      and "sole human" in str(bs.get("accountable_seat", "")),
      "B-LOOP-SOLE chain depth 0 sole human seat")

check("not exercised" in str(r.get("live_half", "")) and "2026-11-24" in str(r.get("live_half", "")),
      "receipt live-half caveat with owner ruling 2026-11-24")
check("unmeasured" in str(r.get("benefit_status", "")), "receipt benefit unmeasured")
ld = r.get("live_document") or {}
check(ld.get("id") == doc_id and ld.get("published_at"), "receipt live document id and publication")
check((r.get("t20_membership") or {}).get("tranche") == 10, "receipt T20 tranche-10 membership")

try:
    ci = json.loads(pathlib.Path(ci_path).read_text(encoding="utf-8"))
except Exception as exc:  # noqa: BLE001
    fails.append(f"CI evidence does not parse: {exc}")
    ci = {}
check(int(ci.get("run_id") or 0) == int(run_id), "CI evidence run id")
check(ci.get("head_sha") == head_sha, "CI evidence head sha")
check(ci.get("conclusion") == "success" and ci.get("event") == "merge_group", "CI evidence success")
citests = ci.get("tests") or {}
for name in ("architecture_and_benefits_acceptance", "architecture_and_benefits_acceptance_one_human"):
    row = citests.get(name) or {}
    check(row.get("result") == "passed" and str(row.get("line", "")).startswith("PASS"),
          f"CI evidence PASS line for {name}")

if fails:
    for message in fails:
        print(f"FAIL: T20TRC.1 {message}")
    sys.exit(1)
PY

  if [ "$f" -eq 0 ]; then
    ok "T20TRC.1 the T12 re-run copy names B-LOOP (raci, dev:alice) and B-LOOP-SOLE (chain depth 0) and cites CI run $RUN_ID at $HEAD_SHA; live half not exercised (owner ruling 2026-11-24); B7 unmeasured"
  fi
}

# ── T20TRC.2 — the T20 pack records the copy instead of to record ───────────────────────────
trc2() {
  local f=0
  python3 -I - <<'PY' || f=1
import pathlib
import re
import sys

CITE_TOKENS = [
    "docs/evidence/t20/tranche-review/tranche-review-copy.md",
    "t12-rerun-receipt.json",
    "01a29783-8ccc-722c-acdf-0780c3a02efe",
    "50740124212",
    "ae6c9ae6f5",
    "architecture_and_benefits_acceptance",
    "architecture_and_benefits_acceptance_one_human",
    "passed",
    "live half not exercised",
    "owner ruling 2026-11-24",
    "B7 remains unmeasured",
]
FORBIDDEN = [
    re.compile(r"(?i)tranche[- ]review'?s? copy[^\n]{0,80}to record"),
    re.compile(r"(?i)U6's tranche-review copy[^\n]{0,120}missing"),
    re.compile(r"(?i)tranche[- ]review'?s? copy[^\n]{0,40}is missing"),
]

rows = {
    "docs/plans/T20/evidence.md": ["| **U6** |", "| U6 records T12's re-run in the tranche review |",
                                     "6. **U6's tranche-review copy**"],
    "docs/plans/T20/bdd-pack.md": ["| T20-U6.3 |", "| T12 re-run names the accountable seat (`T20-U6.3`) |"],
    "docs/plans/T20/closure-review.md": ["5. **The seat read is live.**",
                                          "| U6 | delivered, #1183 (PR #1353) |"],
    "docs/plans/T20/project-wbs-baseline-registers.md": [
        "cannot move a card, U5 proved with Playwright, U6's T12 re-run recorded in the tranche review",
        "| 1.7 | U6 — registration and acceptance |",
        "| D-T20-5 |",
    ],
    "docs/plans/T20/safe-epic.md": ["| PI-7 |", "| remaining (results, not units) |"],
}
fails = []
for path, markers in rows.items():
    p = pathlib.Path(path)
    if not p.is_file():
        fails.append(f"{path} is missing")
        continue
    text = p.read_text(encoding="utf-8")
    for pattern in FORBIDDEN:
        match = pattern.search(text)
        if match:
            fails.append(f"{path} still carries forbidden wording: {match.group(0)!r}")
    lines = text.splitlines()
    for marker in markers:
        idx = next((i for i, line in enumerate(lines) if marker in line), None)
        if idx is None:
            fails.append(f"{path} lacks the updated row {marker!r}")
            continue
        # the paragraph or table row around the marker (join the next 3 lines for wrapped prose)
        block = "\n".join(lines[idx:idx + 4])
        for token in CITE_TOKENS:
            if token not in block:
                fails.append(f"{path} row {marker!r} lacks {token!r}")

if fails:
    for message in fails:
        print(f"FAIL: T20TRC.2 {message}")
    sys.exit(1)
PY

  if [ "$f" -eq 0 ]; then
    ok "T20TRC.2 the T20 pack rows cite the tranche-review copy and receipt, the T12 re-run result, the live-half caveat (owner ruling 2026-11-24) and B7 unmeasured; no to-record/missing wording remains"
  fi
}

# ── T20TRC.3 — the live tranche-review record carries the copy without a forged decision ────
trc3() {
  local f=0
  python3 -I - "$LIVE" "$DOC_ID" "$GATE_ID" <<'PY' || f=1
import json
import pathlib
import sys

live = pathlib.Path(sys.argv[1])
doc_id, gate_id = sys.argv[2], sys.argv[3]
fails = []


def check(condition, message):
    if not condition:
        fails.append(message)


def load(name):
    p = live / name
    if not p.is_file():
        fails.append(f"missing {p}")
        return {}
    try:
        return json.loads(p.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        fails.append(f"{p} does not parse: {exc}")
        return {}

doc = load("document-get.json")
check(doc.get("id") == doc_id, "live document id")
check(doc.get("category") == "tranche-review", "document category tranche-review")
check(doc.get("status") == "active" and doc.get("publishable") is True, "document active and published")
check(bool(doc.get("published_at")), "document published_at set")
check(doc.get("project_id") == "01a1dcb8-d24b-76de-b901-56fd56e001bc", "document is on the P0 project (P0 output class)")
check(doc.get("unit") == "tranche-10", "document unit tranche-10")
body = doc.get("body") or ""
for heading in ("## Evidence", "## Benefit status", "## Risk and issue register", "## Decision"):
    check(heading in body, f"document carries the required heading {heading!r}")
check("T20" in body and "tranche-10" in body and "tranche 10" in body, "document names T20's tranche-10 membership")
block = "\n".join(body.splitlines())
check(any("B-LOOP" in l and "dev:alice" in l and "raci" in l for l in block.splitlines()),
      "document names B-LOOP via raci with dev:alice")
check(any("B-LOOP-SOLE" in l and "chain" in l and "depth 0" in l and "sole human" in l
          for l in block.splitlines()),
      "document names B-LOOP-SOLE via chain depth 0")
check("live half" in body and "not exercised" in body and "2026-11-24" in body,
      "document states the live half was not exercised (owner ruling 2026-11-24)")
check("unmeasured" in body and "B7" in body, "document states the benefit remains unmeasured")
meta = doc.get("meta") or {}
check(meta.get("gate") == gate_id, "document meta.gate names the approved publish gate")
check((meta.get("t20_membership") or {}).get("tranche") == 10 and meta.get("tranche") == 10,
      "document metadata names T20's tranche-10 membership")

# The T20 evidence cites the published document id.
evidence = pathlib.Path("docs/plans/T20/evidence.md").read_text(encoding="utf-8")
check(doc_id in evidence, "docs/plans/T20/evidence.md cites the live document id")
copy = pathlib.Path("docs/evidence/t20/tranche-review/tranche-review-copy.md").read_text(encoding="utf-8")
check(doc_id in copy, "the tranche-review copy cites the live document id")

# The live tranche-10 row and its 2026-11-30 review are unchanged; no review was added.
before_tr = load("tranches-list-before.json")
after_tr = load("tranches-list.json")
b10 = [r for r in (before_tr.get("items") or []) if r.get("number") == 10]
a10 = [r for r in (after_tr.get("items") or []) if r.get("number") == 10]
check(len(a10) == 1, "tranche 10 row present")
if a10:
    check(a10[0].get("id") == "01a1e9e1-28de-7da4-a03d-3147cb34a775", "tranche 10 row id")
    check(a10[0].get("state") == "closed" and a10[0].get("version") == 5, "tranche 10 closed at version 5")
    check(a10 == b10, "tranche 10 row unchanged by the publish")
before_rv = load("tranches-review-list-before.json")
after_rv = load("tranches-review-list.json")
check(len(after_rv.get("items") or []) == len(before_rv.get("items") or []) == 17,
      "the review count stays 17 (no review added)")
check(after_rv.get("items") == before_rv.get("items"), "the tranche review rows are unchanged")
r10 = [r for r in (after_rv.get("items") or [])
       if r.get("tranche_id") == "01a1e9e1-28de-7da4-a03d-3147cb34a775"]
check(len(r10) == 1, "exactly one review for tranche 10")
if r10:
    check(r10[0].get("id") == "01a22b81-b988-7e56-9e59-663baf15b359", "tranche 10 review id")
    check(r10[0].get("decision") == "continue", "tranche 10 review decision continue")
    check(r10[0].get("reviewed_at") == "2026-11-30T08:10:51.635984Z",
          "tranche 10 review date 2026-11-30T08:10:51.635984Z")
    check(r10[0].get("version") == 1, "tranche 10 review version 1")
before_doc = load("document-tranche10-before.json")
after_doc = load("document-tranche10-after.json")
check(after_doc == before_doc, "the existing tranche-10 review document is unchanged")
check(after_doc.get("publishable") is True and after_doc.get("published_at"),
      "the existing tranche-10 review document remains published")

# The only approval is the documents.publish gate, decided by the designated human approver.
request = load("03-approval-request.json")
check(request.get("gate") == "documents.publish" and request.get("kind") == "gate",
      "requested gate is documents.publish")
check(request.get("target") == f"document/{doc_id}", "requested gate targets this document")
check(request.get("requested_by") != "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "the requester is not the approver")
decision = load("04-approval-decision.json")
check(decision.get("schema") == "decisions/v1" and decision.get("dry_run") is False,
      "gate decision receipt schema")
items = decision.get("items") or []
check(len(items) == 1, "exactly one gate decided")
if items:
    item = items[0]
    check(item.get("approval_id") == gate_id and item.get("target") == f"document/{doc_id}",
          "decided gate is this publish gate")
    check(item.get("decision") == "approve" and item.get("state") == "approved",
          "gate approved")
    check(item.get("approver") == "conveyor-approver", "decided by conveyor-approver")
check(decision.get("failed") == [], "no failed decision")

refusal = (live / "02-document-publish-before-approval.txt")
check(refusal.is_file() and "409" in refusal.read_text(encoding="utf-8")
      and "approval_required" in refusal.read_text(encoding="utf-8"),
      "the publish was governed: refused 409 approval_required before the gate")
# No tranche decision action was invoked.
for path in sorted(live.glob("*")):
    if path.is_file():
        text = path.read_text(encoding="utf-8", errors="replace")
        if "== write: tranches.review ==" in text or '"action": "tranches.review"' in text:
            fails.append(f"{path} carries a tranches.review write")

if fails:
    for message in fails:
        print(f"FAIL: T20TRC.3 {message}")
    sys.exit(1)
PY

  if [ "$f" -eq 0 ]; then
    ok "T20TRC.3 live read-back shows published tranche-review document $DOC_ID (active, category tranche-review, T20 membership, B-LOOP/B-LOOP-SOLE table); T20 evidence cites it; the 2026-11-30 review row and tranche-10 row are unchanged and only the documents.publish gate was approved"
  fi
}

case "$only" in
  T20TRC.1) trc1 ;;
  T20TRC.2) trc2 ;;
  T20TRC.3) trc3 ;;
  all|"")
    trc1
    trc2
    trc3
    ;;
  *)
    echo "usage: $0 <T20TRC.1|T20TRC.2|T20TRC.3>" >&2
    exit 2
    ;;
esac

exit "$fail"
