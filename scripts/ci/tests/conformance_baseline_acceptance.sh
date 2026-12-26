#!/usr/bin/env bash
# Conformance-baseline acceptance — the 2026-12-25 remediation owner act (conveyor#3731).
#
# @verify=BASELINE.ACCEPT.1 the accepted baseline names the owner, the decision and the measured snapshot; the blocker record is absent
# @verify=BASELINE.ACCEPT.2 the strict conformance gate passes with an accepted baseline and the committed baseline matches the installed snapshot
# @verify=BASELINE.ACCEPT.3 the gate matches the accepted baseline on the snapshot identity, not the re-pinned manifest, and checks manifest_sha256 against the snapshot pin
#
# The accepted document is produced only by
#   python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --strict --fail-on P0,P1 \
#     --accept-baseline --baseline docs/evidence/conformance-baseline.json --accepted-by ... \
#     --approver ... --acceptance-ref ... --delegation-ref ...
# over the superseding 2026-12-25 snapshot (manifest sha256 81ca85c5…, snapshot 9657884d… refreshed for bundle 0637672469, manifest sha256 23d6a6a4…; accepted_at is measured after snapshot.generated_at).
# Offline; the installed-snapshot half of BASELINE.ACCEPT.2 is skipped with a statement when
# docs/design/data/manifest.json is absent.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
tmp="$(mktemp -d "${TMPDIR:-/tmp}/baseline-acceptance.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  return 1
}

# ---------------------------------------------------------------- BASELINE.ACCEPT.1
if runs BASELINE.ACCEPT.1; then
  if python3 -I - <<'PY'
import json
import sys
from datetime import date, datetime, timezone
from pathlib import Path

baseline_path = Path("docs/evidence/conformance-baseline.json")
blocker_path = Path("docs/evidence/conformance-baseline-blocker.json")
pin_path = Path("docs/evidence/design-pack-snapshot-pin.json")
problems = []
if not baseline_path.is_file():
    print("missing docs/evidence/conformance-baseline.json", file=sys.stderr)
    sys.exit(1)
doc = json.loads(baseline_path.read_text(encoding="utf-8"))
if doc.get("version") != 1:
    problems.append(f"version is {doc.get('version')!r}, expected 1")
if doc.get("standard") != "governance/conformance.json":
    problems.append(f"standard is {doc.get('standard')!r}, expected governance/conformance.json")
if doc.get("status") == "proposed":
    problems.append("baseline is a proposal, not an acceptance")
for field in ("accepted_at", "accepted_by", "approver", "acceptance_ref", "delegation_ref"):
    if not str(doc.get(field) or "").strip():
        problems.append(f"header is missing {field}")
if doc.get("approver") != "the programme owner":
    problems.append(f"approver is {doc.get('approver')!r}, expected the programme owner")
if "proxy session" not in str(doc.get("accepted_by") or ""):
    problems.append("accepted_by does not name the owner's proxy session honestly")
for field in ("acceptance_ref", "delegation_ref"):
    if "owner direction 2026-12-25" not in str(doc.get(field) or ""):
        problems.append(f"{field} does not cite the owner direction 2026-12-25")
snapshot = doc.get("snapshot") or {}
try:
    accepted_at = datetime.fromisoformat(str(doc.get("accepted_at")).replace("Z", "+00:00"))
    if accepted_at.tzinfo is None:
        problems.append("accepted_at is not timezone-aware")
    else:
        generated = datetime.fromisoformat(str(snapshot.get("generated_at")).replace("Z", "+00:00"))
        if generated.tzinfo is None:
            generated = generated.replace(tzinfo=timezone.utc)
        if accepted_at < generated:
            problems.append(
                f"accepted_at {accepted_at.isoformat()} predates snapshot.generated_at {generated.isoformat()}"
            )
except (TypeError, ValueError):
    problems.append(f"accepted_at is not a parseable ISO datetime: {doc.get('accepted_at')!r}")
expected_snapshot = {
    "git_sha": "9657884d89bd6a1acd5ec9a572afd4d056f942e8",
    "generated_at": "2026-12-26T08:06:21.627925+00:00",
    "manifest_sha256": "23d6a6a4c5d499cdcc192d71e1a47da917b40fcb55ff7ec80d91bb12e2096073",
    "outputs": 2258,
}
for field, want in expected_snapshot.items():
    got = snapshot.get(field)
    if str(got) != str(want):
        problems.append(f"snapshot.{field} is {got!r}, expected {want!r}")
if not pin_path.is_file():
    problems.append("docs/evidence/design-pack-snapshot-pin.json is absent")
else:
    pin = json.loads(pin_path.read_text(encoding="utf-8"))
    if pin.get("bundle_manifest_sha256") != snapshot.get("manifest_sha256"):
        problems.append(
            "snapshot.manifest_sha256 does not match the snapshot pin bundle_manifest_sha256"
        )
    if pin.get("generated_at") != snapshot.get("generated_at"):
        problems.append("snapshot.generated_at does not match the snapshot pin")
    if pin.get("outputs") != snapshot.get("outputs"):
        problems.append("snapshot.outputs does not match the snapshot pin")
entries = doc.get("entries")
if not isinstance(entries, list):
    problems.append("entries is not a list")
else:
    if len(entries) != 52:
        problems.append(f"entries carries {len(entries)} entries, expected 52")
    severe = [e for e in entries if e.get("severity") in {"P0", "P1"}]
    dispositions = {"rework", "fold", "waiver", "correct-the-claim", "unprovable"}
    today = datetime.now(timezone.utc).date()
    for entry in entries:
        name = f"{entry.get('rule')} {entry.get('subject')}"
        if not str(entry.get("rule") or "").strip() or not str(entry.get("subject") or "").strip():
            problems.append(f"entry has no rule/subject: {name}")
        if not str(entry.get("owner") or "").strip():
            problems.append(f"entry has no owner: {name}")
        if entry.get("disposition") not in dispositions:
            problems.append(f"entry has an invalid disposition: {name}")
        expires = str(entry.get("expires") or "").strip()
        try:
            expiry = date.fromisoformat(expires)
            if expiry <= today:
                problems.append(f"entry expiry is not in the future: {name} ({expires})")
        except ValueError:
            problems.append(f"entry has an unparseable expiry: {name} ({expires!r})")
        reason = str(entry.get("reason") or "")
        if "accepted in the 2026-12-25 remediation baseline" not in reason:
            problems.append(f"entry reason does not state the 2026-12-25 acceptance: {name}")
        if "proposed at the U1 baseline" in reason:
            problems.append(f"entry reason still carries the old proposal boilerplate: {name}")
    p0 = sum(1 for e in severe if e.get("severity") == "P0")
    p1 = sum(1 for e in severe if e.get("severity") == "P1")
    if (p0, p1) != (17, 35):
        problems.append(f"severe entries are {p0} P0/{p1} P1, expected 17 P0/35 P1")
if blocker_path.exists():
    problems.append("docs/evidence/conformance-baseline-blocker.json still exists")
if problems:
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
  then ok "BASELINE.ACCEPT.1"; else bad "BASELINE.ACCEPT.1"; fi
fi

# ---------------------------------------------------------------- BASELINE.ACCEPT.2
if runs BASELINE.ACCEPT.2; then
  out=""
  passed=1
  if out=$(bash scripts/ci/conformance-gate.sh --self-test 2>&1) &&
    printf '%s' "$out" | grep -q 'conformance gate self-test: OK'; then
    :
  else
    printf '%s\n' "$out" | tail -20 >&2
    passed=0
  fi
  if [ -f docs/design/data/manifest.json ]; then
    out=""
    if out=$(bash scripts/ci/conformance-gate.sh --snapshot docs/design/data \
      --baseline docs/evidence/conformance-baseline.json \
      --blocker "$tmp/no-blocker.json" 2>&1) &&
      printf '%s' "$out" | grep -q 'ok: conformance gate: strict audit OK' &&
      printf '%s' "$out" | grep -q '52 P0/P1 gap(s) accepted'; then
      ok "BASELINE.ACCEPT.2 the committed baseline passes the gate against the installed snapshot"
    else
      printf '%s\n' "$out" | tail -20 >&2
      bad "BASELINE.ACCEPT.2 the committed baseline did not pass the gate against the installed snapshot"
      passed=0
    fi
  else
    ok "BASELINE.ACCEPT.2 committed-baseline snapshot check skipped: docs/design/data/manifest.json absent"
  fi
  if [ "$passed" -eq 1 ]; then ok "BASELINE.ACCEPT.2"; else bad "BASELINE.ACCEPT.2"; fi
fi

# ---------------------------------------------------------------- BASELINE.ACCEPT.3
# The gate's identity rule: the accepted baseline matches on git_sha/generated_at/outputs so a
# re-pinned manifest still passes; a different snapshot release is refused; and the baseline's
# manifest_sha256 is provenance checked against the committed snapshot pin. Each case is a named
# fixture in the gate self-test; this asserts both the exit and the named case.
if runs BASELINE.ACCEPT.3; then
  out=""
  if out=$(bash scripts/ci/conformance-gate.sh --self-test 2>&1) &&
    printf '%s' "$out" | grep -qF 'ok: self-test a re-pinned manifest keeps the accepted baseline matched (identity is git_sha/generated_at/outputs)' &&
    printf '%s' "$out" | grep -qF 'ok: self-test a baseline accepted for another snapshot release is named as a mismatch' &&
    printf '%s' "$out" | grep -qF 'ok: self-test a baseline whose manifest_sha256 does not match the snapshot pin is refused'; then
    ok "BASELINE.ACCEPT.3"
  else
    printf '%s\n' "$out" | tail -20 >&2
    bad "BASELINE.ACCEPT.3"
  fi
fi

[ "$fail" -eq 0 ] && echo "ok: all"
exit "$fail"
