#!/bin/bash
# conveyor#1046 — record the tranche-12 `continue` review on the live record, publish its
# document and read every result back.
#
#   BIN=/tmp/conv1046-bin.sh SNAP=/tmp/tr12-review-snap/data \
#   EXIT=/tmp/tr12-review-snap/exit.json OUT=/tmp/tr12-review-snap/review.json \
#   docs/evidence/tranche-review/inputs/tranche-12/run-review.sh
#
#   DRY=1 ...   # derive the evidence and print every payload; invoke nothing
#   AUDIT=...   # the conformance report at the same snapshot; derived when unset
#   KEEP=1      # keep the working directory (the act inputs/results) for the evidence capture
#
# Stops on the first refusal. Writes OUT as JSON with every id and version. The acts, their
# envelopes and their read-backs are the tr8 capture (docs/evidence/tranche-review/tranche-8)
# with the current contracts: approval_id is call-level for tranches.review, documents.publish
# needs If-Match, and the review id is read back from tranches.review_list.
set -euo pipefail

: "${BIN:?set BIN (the record CLI shim)}"
: "${SNAP:?set SNAP (the snapshot data dir)}"
: "${EXIT:?set EXIT (check-tranche-exit.py --json-out at the same snapshot)}"
: "${OUT:?set OUT (the JSON result path)}"
DRY=${DRY:-0}
KEEP=${KEEP:-0}
TENANT=${TENANT:-nonagentic}

TR12=01a1e9e1-3c15-7bd6-9249-1327c195635d
TR13_NUMBER=13
MEMBER=T15
PROGRAMME=01a1d039-0d24-7d16-ae52-4841e96ccfac
DOC_PROJECT=01a1dcb8-d24b-76de-b901-56fd56e001bc
DELEG=01a2021d-cca2-757c-bfc2-21bd4e4b6d85
REQUESTER=01a1efd4-c3e5-7b74-b32b-1b15683a8c4e
APPROVER=01a1e8a7-8b23-76a9-9114-aafb95f7a545
DOC_ACTOR=${DOC_ACTOR:-$REQUESTER}
EVIDENCE_PY=${EVIDENCE_PY:-$(cd "$(dirname "$0")" && pwd)/evidence.py}
ROOT=$(git rev-parse --show-toplevel)

WORK=$(mktemp -d "${TMPDIR:-/tmp}/tr12-review.XXXXXX")
trap '[ "$KEEP" = 1 ] || rm -rf "$WORK"' EXIT

say() { printf '%s\n' "$*"; }
die() { printf 'REFUSED: %s\n' "$*" >&2; exit 1; }

invoke() { # invoke <action> <actor> [extra flags...]  (payload on stdin)
  local name=$1 actor=$2; shift 2
  if [ "$DRY" = 1 ]; then
    cat > "$WORK/payload-$name.json"
    say ""
    say "== DRY $name (actor $actor) =="
    python3 -m json.tool "$WORK/payload-$name.json"
    return 0
  fi
  "$BIN" admin action invoke --tenant "$TENANT" --name "$name" \
    --actor-id "$actor" --input /dev/stdin "$@"
}

say "== 1. derive the tranche-12 evidence from $SNAP =="
if [ -z "${AUDIT:-}" ]; then
  say "   (no AUDIT given: running audit-programme-conformance.py --report at the snapshot)"
  mkdir -p "$WORK/audit"
  python3 "$ROOT/scripts/audit-programme-conformance.py" --snapshot "$SNAP" --report \
    --out "$WORK/audit" > "$WORK/audit.log" 2>&1 \
    || die "the conformance audit failed; see $WORK/audit.log"
  AUDIT="$WORK/audit/conformance-gap-register.json"
fi
[ -f "$AUDIT" ] || die "audit report not found: $AUDIT"
python3 "$EVIDENCE_PY" "$SNAP" --tranche 12 --members "$MEMBER" --exit "$EXIT" --audit "$AUDIT" \
  > "$WORK/evidence.json" || die "evidence derivation failed (stale exit, open member or empty class)"
python3 - "$WORK/evidence.json" "$MEMBER" <<'PY' || die "the evidence is missing a key the review records"
import json, sys
e = json.load(open(sys.argv[1]))
need = ("snapshot_sha", "snapshot_manifest_sha256", "baselines", "benefit_status",
        "risk_register", "detail")
missing = [k for k in need if k not in e]
if missing:
    sys.exit("missing evidence keys: " + ", ".join(missing))
for key in ("baselines", "benefit_status", "risk_register"):
    ids = e[key]
    if not isinstance(ids, list) or not ids or not all(isinstance(x, str) for x in ids):
        sys.exit("%s is not a non-empty array of id strings" % key)
exit_ = e["detail"].get("exit", {}).get("members", {}).get(sys.argv[2], {})
zero = e["detail"].get("zero_open", {}).get(sys.argv[2])
print("snapshot_sha=" + str(e["snapshot_sha"]))
print("evidence: baselines=%d benefit_status=%d risk_register=%d"
      % tuple(len(e[k]) for k in ("baselines", "benefit_status", "risk_register")))
print("exit: %s=%s (%s); zero_open=%s" % (sys.argv[2], exit_.get("state"),
                                          exit_.get("reason"), zero))
PY

if [ "$DRY" = 1 ]; then
  say ""
  say "== DRY: the payloads the live act would send (placeholders for ids created at run) =="
  python3 - "$WORK/evidence.json" "$TR12" "$DELEG" "$MEMBER" "$TR13_NUMBER" \
    > "$WORK/request.json" <<'PY'
import json, sys
evidence = json.load(open(sys.argv[1]))
tr12, deleg, member, next_num = sys.argv[2:6]
exitm = evidence.get("detail", {}).get("exit", {}).get("members", {}).get(member, {})
review = {"id": tr12, "decision": "continue", "delegation_ref": deleg, "evidence": evidence}
description = ("Record the tranche-12 review: continue on the fresh deployed-head exit (%s %s, "
               "green and fresh at %s), the zero-open member register, the approved baselines, "
               "the benefit status and the risk register; closes tranche 12 and authorises "
               "tranche %s" % (member, exitm.get("reason", "?"), evidence.get("snapshot_sha"),
                               next_num))
json.dump({"input": {"gate": "tranches.review", "kind": "action",
                     "action": "tranches.review", "input": review,
                     "proposed_input": review, "description": description,
                     "proposed_answer": "continue"}}, sys.stdout)
PY
  printf '%s\n' '{"approval_id":"<APPROVAL_ID>","decision":"approve","delegation_ref":"'"$DELEG"'","note":"continue: the tranche-12 exit is green and fresh at the deployed head and its member carries zero open packages; authorise tranche 13"}' \
    > "$WORK/decide.json"
  python3 - "$WORK/evidence.json" "$TR12" "$DELEG" > "$WORK/review.json" <<'PY'
import json, sys
json.dump({"id": sys.argv[2], "decision": "continue", "delegation_ref": sys.argv[3],
           "evidence": json.load(open(sys.argv[1]))}, sys.stdout)
PY
  printf '%s\n' '{"tr12":{"id":"'"$TR12"'","state":"closed","review_at":"<REVIEWED_AT>"},"tr13":{"id":"<TR13_ID>","state":"authorised","authorisation_review_id":"<REVIEW_ID>"},"review":{"id":"<REVIEW_ID>","reviewed_at":"<REVIEWED_AT>"}}' \
    > "$WORK/readback-dry.json"
  python3 "$(dirname "$0")/compose_body.py" "$WORK/evidence.json" "$WORK/readback-dry.json" \
    "$DOC_PROJECT" "$REQUESTER" "$APPROVER" "$DELEG" "<APPROVAL_ID>" > "$WORK/compose.json"
  printf '%s\n' '{"id":"<DOCUMENT_ID>","publish":true}' > "$WORK/publish.json"
  invoke approvals.request "$REQUESTER" < "$WORK/request.json"
  invoke approvals.decide "$APPROVER" < "$WORK/decide.json"
  invoke tranches.review "$APPROVER" --approval-id "<APPROVAL_ID>" < "$WORK/review.json"
  invoke documents.compose "$DOC_ACTOR" < "$WORK/compose.json"
  invoke documents.publish "$DOC_ACTOR" --if-match "<DOCUMENT_VERSION>" < "$WORK/publish.json"
  say ""
  say "DRY: no action invoked; the live act sends the same payloads with the ids the read-backs create."
  exit 0
fi

say "== 2. pre-state: tranches.list (tr12 authorised unreviewed, tr13 planned) =="
printf '{"programme_id":"%s"}\n' "$PROGRAMME" | invoke tranches.list "$APPROVER" \
  > "$WORK/tranches-before.json"
python3 - "$WORK/tranches-before.json" "$TR12" "$TR13_NUMBER" <<'PY' || die "the tranche record is not in the reviewable pre-state"
import json, sys
d = json.load(open(sys.argv[1]))
items = d.get("items", d if isinstance(d, list) else [])
def state(r):
    return r.get("state", r.get("status"))
tr12 = next((r for r in items if str(r.get("id")) == sys.argv[2]), None)
tr13 = next((r for r in items if str(r.get("number")) == sys.argv[3]), None)
problems = []
if tr12 is None:
    problems.append("tranche 12 is absent")
elif state(tr12) != "authorised":
    problems.append("tr12 state=%r, expected 'authorised' (already reviewed? read back and "
                    "write the receipt, never review twice)" % state(tr12))
if tr12 is not None and tr12.get("review_at"):
    problems.append("tr12 already carries review_at=%r" % tr12.get("review_at"))
if tr13 is None:
    problems.append("tranche 13 is absent")
elif state(tr13) != "planned":
    problems.append("tr13 state=%r, expected 'planned'" % state(tr13))
if problems:
    sys.exit("; ".join(problems))
print("pre-state: tr12 authorised, review_at null; tr13 planned")
PY

say "== 3. approvals.request (requester) with the derived evidence =="
python3 - "$WORK/evidence.json" "$TR12" "$DELEG" "$MEMBER" "$TR13_NUMBER" \
  > "$WORK/request.json" <<'PY'
import json, sys
evidence = json.load(open(sys.argv[1]))
tr12, deleg, member, next_num = sys.argv[2:6]
exitm = evidence.get("detail", {}).get("exit", {}).get("members", {}).get(member, {})
review = {"id": tr12, "decision": "continue", "delegation_ref": deleg, "evidence": evidence}
description = ("Record the tranche-12 review: continue on the fresh deployed-head exit (%s %s, "
               "green and fresh at %s), the zero-open member register, the approved baselines, "
               "the benefit status and the risk register; closes tranche 12 and authorises "
               "tranche %s" % (member, exitm.get("reason", "?"), evidence.get("snapshot_sha"),
                               next_num))
json.dump({"input": {"gate": "tranches.review", "kind": "action",
                     "action": "tranches.review", "input": review,
                     "proposed_input": review, "description": description,
                     "proposed_answer": "continue"}}, sys.stdout)
PY
invoke approvals.request "$REQUESTER" < "$WORK/request.json" > "$WORK/approval.json"
APPROVAL=$(python3 - "$WORK/approval.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
a = d.get("id") or d.get("approval_id")
if not a:
    sys.exit("approvals.request returned no approval id")
print(a)
PY
) || die "approvals.request returned no approval id"
say "approval=$APPROVAL target=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("target",""))' "$WORK/approval.json")"

say "== 4. approvals.decide (distinct approver, rule under the delegation) =="
python3 - "$APPROVAL" "$DELEG" > "$WORK/decide.json" <<'PY'
import json, sys
json.dump({
    "approval_id": sys.argv[1],
    "decision": "approve",
    "delegation_ref": sys.argv[2],
    "note": "continue: the tranche-12 exit is green and fresh at the deployed head and its "
            "member carries zero open packages; authorise tranche 13",
}, sys.stdout)
PY
invoke approvals.decide "$APPROVER" < "$WORK/decide.json" > "$WORK/decide-out.json"
python3 - "$WORK/decide-out.json" <<'PY' || die "the approval was not decided approve"
import json, sys
d = json.load(open(sys.argv[1]))
status = str(d.get("status", "approved"))
if status not in ("approved", "decided"):
    sys.exit("decision status: " + status)
print("approval_status=" + status)
PY

say "== 5. tranches.review continue (call-level --approval-id) =="
python3 - "$WORK/evidence.json" "$TR12" "$DELEG" > "$WORK/review.json" <<'PY'
import json, sys
json.dump({"id": sys.argv[2], "decision": "continue", "delegation_ref": sys.argv[3],
           "evidence": json.load(open(sys.argv[1]))}, sys.stdout)
PY
invoke tranches.review "$APPROVER" --approval-id "$APPROVAL" < "$WORK/review.json" \
  > "$WORK/review-out.json"
python3 - "$WORK/review-out.json" <<'PY' || die "tranches.review did not close tranche 12"
import json, sys
d = json.load(open(sys.argv[1]))
state = d.get("state", d.get("status"))
if state != "closed" or not d.get("review_at"):
    sys.exit("review returned state=%r review_at=%r" % (state, d.get("review_at")))
print("tr12 state=%s review_at=%s" % (state, d.get("review_at")))
PY

say "== 6. read back tranches.list and tranches.review_list =="
printf '{"programme_id":"%s"}\n' "$PROGRAMME" | invoke tranches.list "$APPROVER" \
  > "$WORK/tranches-after.json"
printf '{"programme_id":"%s"}\n' "$PROGRAMME" | invoke tranches.review_list "$APPROVER" \
  > "$WORK/review-list.json"
python3 - "$WORK/tranches-after.json" "$WORK/review-list.json" "$TR12" \
  "$WORK/readback.json" <<'PY' || die "read-back failed: tr12 not closed, or tr13 not authorised"
import json, sys
d = json.load(open(sys.argv[1]))
items = d.get("items", d if isinstance(d, list) else [])
def state(r):
    return r.get("state", r.get("status"))
tr12 = next((r for r in items if str(r.get("id")) == sys.argv[3]), None)
tr13 = next((r for r in items if str(r.get("number")) == "13"), None)
rl = json.load(open(sys.argv[2]))
reviews = rl.get("items", rl if isinstance(rl, list) else [])
mine = [r for r in reviews if str(r.get("tranche_id")) == sys.argv[3]]
mine.sort(key=lambda r: str(r.get("reviewed_at")))
review = mine[-1] if mine else None
problems = []
if tr12 is None:
    problems.append("tr12 absent")
else:
    if state(tr12) != "closed":
        problems.append("tr12 state=%r, expected 'closed'" % state(tr12))
    if not tr12.get("review_at"):
        problems.append("tr12 review_at is empty")
if tr13 is None:
    problems.append("tr13 absent")
else:
    if state(tr13) != "authorised":
        problems.append("tr13 state=%r, expected 'authorised'" % state(tr13))
    if not tr13.get("authorisation_review_id"):
        problems.append("tr13 authorisation_review_id is empty")
if review is None:
    problems.append("no tranche-12 row in tranches.review_list")
else:
    if tr13 is not None and str(tr13.get("authorisation_review_id")) != str(review.get("id")):
        problems.append("tr13 names review %r, review_list's newest is %r"
                        % (tr13.get("authorisation_review_id"), review.get("id")))
    # Both values come from the same row, but serialise through different shapes; compare to the
    # second so a sub-second format difference cannot abort after the irreversible review write.
    if tr12 is not None and str(tr12.get("review_at"))[:19] != str(review.get("reviewed_at"))[:19]:
        problems.append("tr12 review_at %r != the review's reviewed_at %r"
                        % (tr12.get("review_at"), review.get("reviewed_at")))
if problems:
    sys.exit("; ".join(problems))
json.dump({"tr12": tr12, "tr13": tr13, "review": review}, open(sys.argv[4], "w"), indent=1)
print("tr12=%s closed review_at=%s" % (tr12.get("id"), tr12.get("review_at")))
print("review=%s reviewed_at=%s" % (review.get("id"), review.get("reviewed_at")))
print("tr13=%s authorised authorisation_review_id=%s"
      % (tr13.get("id"), tr13.get("authorisation_review_id")))
PY

say "== 7. documents.compose (P0, tranche-review, tranche-12) =="
python3 "$(dirname "$0")/compose_body.py" "$WORK/evidence.json" "$WORK/readback.json" \
  "$DOC_PROJECT" "$REQUESTER" "$APPROVER" "$DELEG" "$APPROVAL" > "$WORK/compose.json"
invoke documents.compose "$DOC_ACTOR" < "$WORK/compose.json" > "$WORK/compose-out.json"
DOC=$(python3 - "$WORK/compose-out.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
if not d.get("id"):
    sys.exit("documents.compose returned no document id")
print(d["id"])
PY
) || die "documents.compose returned no document id"
say "document=$DOC"

say "== 8. documents.publish (If-Match is required) =="
printf '{"project_id":"%s","category":"tranche-review"}\n' "$DOC_PROJECT" \
  | invoke documents.list "$DOC_ACTOR" > "$WORK/documents.json"
DOC_VERSION=$(python3 - "$WORK/documents.json" "$DOC" "$WORK/compose-out.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
items = d.get("items", d if isinstance(d, list) else [])
row = next((x for x in items if str(x.get("id")) == sys.argv[2]), None)
v = row.get("version") if row else None
if v is None:
    v = json.load(open(sys.argv[3])).get("version")
if v is None:
    sys.exit("no version for the composed document")
print(v.strip('"') if isinstance(v, str) else v)
PY
) || die "could not read the composed document's version"
say "document=$DOC version=$DOC_VERSION"
printf '{"id":"%s","publish":true}\n' "$DOC" > "$WORK/publish.json"
invoke documents.publish "$DOC_ACTOR" --if-match "$DOC_VERSION" < "$WORK/publish.json" \
  > "$WORK/publish-out.json"

say "== 9. documents.get: published_at and the four headings =="
printf '{"id":"%s"}\n' "$DOC" | invoke documents.get "$DOC_ACTOR" > "$WORK/documents-get.json"
python3 - "$WORK/documents-get.json" "$DOC" <<'PY' || die "the document read-back is incomplete"
import json, re, sys
d = json.load(open(sys.argv[1]))
need = ["Evidence", "Benefit status", "Risk and issue register", "Decision"]
heads = re.findall(r"^## (.+)$", d.get("body") or "", re.M)
missing = [h for h in need if h not in heads]
problems = []
if str(d.get("id")) != sys.argv[2]:
    problems.append("documents.get returned %r" % d.get("id"))
if not d.get("published_at"):
    problems.append("published_at is empty")
if missing:
    problems.append("missing headings: " + ", ".join(missing))
if problems:
    sys.exit("; ".join(problems))
print("published=%s published_at=%s headings=%d"
      % (d.get("id"), d.get("published_at"), len(heads)))
PY

say "== 10. write $OUT =="
python3 - "$OUT" "$WORK" <<'PY'
import json, os, sys
out, work = sys.argv[1], sys.argv[2]
def load(name):
    return json.load(open(os.path.join(work, name)))
e = load("evidence.json"); rb = load("readback.json")
approval = load("approval.json"); decide = load("decide-out.json")
doc = load("documents-get.json")
result = {
    "snapshot_sha": e.get("snapshot_sha"),
    "snapshot_manifest_sha256": e.get("snapshot_manifest_sha256"),
    "snapshot_migration": e.get("snapshot_migration"),
    "exit": e.get("detail", {}).get("exit"),
    "zero_open": e.get("detail", {}).get("zero_open"),
    "approval": approval.get("id"),
    "approval_target": approval.get("target"),
    "approval_status": decide.get("status", "approved"),
    "tr12": rb["tr12"].get("id"),
    "tr12_state": rb["tr12"].get("state"),
    "tr12_review_at": rb["tr12"].get("review_at"),
    "review": rb["review"].get("id"),
    "reviewed_at": rb["review"].get("reviewed_at"),
    "tr13": rb["tr13"].get("id"),
    "tr13_state": rb["tr13"].get("state"),
    "tr13_authorisation_review_id": rb["tr13"].get("authorisation_review_id"),
    "document": doc.get("id"),
    "document_version": doc.get("version"),
    "published_at": doc.get("published_at"),
}
json.dump(result, open(out, "w"), indent=1)
print("wrote " + out)
PY
say "DONE"
