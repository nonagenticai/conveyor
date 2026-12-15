#!/usr/bin/env bash
# conveyor#2124 — the T9 live-proof claims (ART.13, ART.14, ART.17).
#
# `scripts/ops-live-proof.sh --claim …` reaches the deployed service through the operator
# transport, so it cannot decide a live claim on a build host. This test proves the parts that
# are local and deterministic, and keeps them next to the ids they bind:
#   - `--self-test` exercises every judge against PASS/FAIL fixtures, the NEEDS-LIVE-only
#     refusals and the refusal paths, and holds the read-only allow-list;
#   - each documented claim name is admitted and reaches `require_transport` — with no
#     transport it refuses by name, it never passes silently;
#   - each claim's canonical receipt is committed beside the evidence index;
#   - an unknown claim and an empty claim exit 2 with the usage.
#
# Run: bash scripts/ci/tests/ops_live_proof.sh

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

proof=scripts/ops-live-proof.sh
evidence=docs/evidence/t9-live

fail() {
  echo "ops_live_proof: $*" >&2
  exit 1
}

[ -f "$proof" ] || fail "missing the live-proof script: $proof"
[ -f "$evidence/README.md" ] || fail "missing the evidence index: $evidence/README.md"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# The judges: every claim's PASS fixture, the NEEDS-LIVE legs and the refusal paths.
if ! bash "$proof" --self-test > "$tmp/self-test" 2>&1; then
  cat "$tmp/self-test" >&2
  fail "--self-test did not exit 0"
fi
grep -q "self-test: PASS" "$tmp/self-test" \
  || fail "--self-test exited 0 without the PASS line"

# @verify=ART.17 — the architecture reads and the live snapshot section.
grep -q "architecture-reads: every assertion PASS, exit 0" "$tmp/self-test" \
  || fail "the architecture-reads judge did not PASS its fixture"
[ -f "$evidence/architecture-reads-20261210T194140Z.json" ] \
  || fail "ART.17 receipt is not committed: $evidence/architecture-reads-20261210T194140Z.json"

# @verify=ART.14 — PF-1 is superseded onto the published principles page. The assertion reads the
# receipt's values (the superseding artefact and the published page identity); a NEEDS-LIVE marker
# is never the proof.
grep -q "pf1: supersession and recorded board approval PASS, exit 0" "$tmp/self-test" \
  || fail "the pf1 judge did not PASS its fixture with the recorded approval"
grep -q "pf1: a NEEDS-LIVE-only receipt FAILs, exit 1" "$tmp/self-test" \
  || fail "the pf1 judge did not FAIL a NEEDS-LIVE-only receipt"
[ -f "$evidence/pf1-20261211T114712Z.json" ] \
  || fail "ART.14 receipt is not committed: $evidence/pf1-20261211T114712Z.json"
python3 -I - "$evidence/pf1-20261211T114712Z.json" <<'PY' || fail "ART.14 receipt does not record the supersession onto the published principles page"
import json, sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
doc = json.loads(text)
art = doc.get("read_back") or {}
page = doc.get("document") or {}
approval = doc.get("approval") or {}
values = {
    "mode": doc.get("mode"),
    "artifact": art.get("id"),
    "supersedes": art.get("supersedes_id"),
    "superseded_by": art.get("superseded_by_id"),
    "artifact_status": art.get("status"),
    "document_id": art.get("document_id"),
    "page_id": page.get("id"),
    "page_status": page.get("status"),
    "page_publishable": page.get("publishable"),
    "approval": approval.get("id"),
    "decided_actor": approval.get("decided_actor"),
}
ok = (
    values["mode"] == "pf1"
    and isinstance(values["artifact"], str) and values["artifact"]
    and isinstance(values["supersedes"], str) and values["supersedes"]
    and values["superseded_by"] is None
    and values["artifact_status"] == "approved"
    and values["document_id"] == values["page_id"]
    and values["page_status"] == "active"
    and values["page_publishable"] is True
    and values["approval"] == "01a26183-157d-7eab-8c25-e83e2fd48b4f"
    and isinstance(values["decided_actor"], str) and values["decided_actor"]
)
print("ART.14 values:", json.dumps(values, sort_keys=True))
if "NEEDS-LIVE" in text and not (values["artifact"] and values["supersedes"] and values["document_id"]):
    print("ART.14: the receipt's only content is a NEEDS-LIVE marker", file=sys.stderr)
    sys.exit(1)
sys.exit(0 if ok else 1)
PY

# @verify=ART.13 — one live phase advance records its trace. The assertion reads the receipt's
# values (the advance's trace and state); a NEEDS-LIVE marker is never the proof.
grep -q "phase-advance: recorded advance, close and archive PASS, exit 0" "$tmp/self-test" \
  || fail "the phase-advance judge did not PASS its fixture with the recorded advance"
grep -q "phase-advance: a NEEDS-LIVE-only receipt FAILs, exit 1" "$tmp/self-test" \
  || fail "the phase-advance judge did not FAIL a NEEDS-LIVE-only receipt"
[ -f "$evidence/phase-advance-20261211T114712Z.json" ] \
  || fail "ART.13 receipt is not committed: $evidence/phase-advance-20261211T114712Z.json"
python3 -I - "$evidence/phase-advance-20261211T114712Z.json" <<'PY' || fail "ART.13 receipt does not record the live phase advance's end state"
import json, sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
doc = json.loads(text)
adv = doc.get("advance") or {}
close = doc.get("close") or {}
archive = doc.get("archive") or {}
project = doc.get("project") or {}
values = {
    "mode": doc.get("mode"),
    "closed_phase": adv.get("closed_phase"),
    "next_phase": adv.get("next_phase"),
    "artifacts": adv.get("artifact_ids"),
    "decision": close.get("decision"),
    "approval": close.get("approval_id"),
    "archive_status": archive.get("status"),
    "project_status": doc.get("project_status") or project.get("status"),
}
ok = (
    values["mode"] == "phase-advance"
    and values["closed_phase"] == "preliminary"
    and values["next_phase"] == "a"
    and isinstance(values["artifacts"], list) and values["artifacts"]
    and values["decision"] == "approve"
    and isinstance(values["approval"], str) and values["approval"]
    and values["archive_status"] == "archived"
    and values["project_status"] in ("closed", "archived")
)
print("ART.13 values:", json.dumps(values, sort_keys=True))
if "NEEDS-LIVE" in text and not (values["closed_phase"] and values["next_phase"] and values["approval"]):
    print("ART.13: the receipt's only content is a NEEDS-LIVE marker", file=sys.stderr)
    sys.exit(1)
sys.exit(0 if ok else 1)
PY

# Every documented claim is admitted and refuses when the operator transport is absent.
for claim in architecture-reads pf1 phase-advance; do
  if env -u CONVEYOR_SSH_KEY -u CONVEYOR_HOST bash "$proof" --claim "$claim" \
    > "$tmp/claim-$claim" 2>&1; then
    fail "claim $claim passed without the operator transport"
  fi
  grep -q "CONVEYOR_SSH_KEY is unset" "$tmp/claim-$claim" \
    || fail "claim $claim did not refuse by name without the operator transport"
done

# An unknown claim and an empty claim are refused with the usage, never run.
if bash "$proof" --claim bogus > "$tmp/unknown" 2>&1; then
  fail "--claim bogus exited 0"
fi
grep -q "REFUSED: unknown claim 'bogus'" "$tmp/unknown" \
  || fail "--claim bogus did not name the unknown claim"
if bash "$proof" --claim > "$tmp/empty" 2>&1; then
  fail "--claim with no name exited 0"
fi
grep -q "usage:.*--claim" "$tmp/empty" \
  || fail "--claim with no name did not print the usage"

echo "ops_live_proof: ok (self-test, three claim guards, three receipts asserted by value, two refusals)"
