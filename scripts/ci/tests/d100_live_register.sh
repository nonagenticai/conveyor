#!/usr/bin/env bash
# conveyor#3183 — seed the PF-1 v5 decision (D100) into the live decision register and
# published pack. Prepared-state harness: offline, static; reads committed files plus the
# materialised design-pack snapshot under docs/design/data (artefacts.json, and msp.json /
# architecture.json for D100REG.2). That snapshot is a gitignored build output and is absent in
# a clean checkout; materialise it with `bash scripts/ci/fetch-design-pack.sh` first. No
# network, no clock, no database and no live write.
#
# @verify=D100REG.1  the live register carries spec-d100 without changing other rows.
#   Prepared state: the SPEC §15.1 D100 source row exists and matches the prepared row
#   content and pinned content_sha256; the seed expects 111 rows (42 adr + 69 spec,
#   approved 106) after ADR 0042; the prepared live act names
#   `scripts/seed-adr-register.py --apply` through `decisions.*` and the idempotent
#   re-run expectation; the live row is honestly recorded as live-pending. Negative
#   fixtures: an invented live row claimed present, a hash mismatch, and a
#   session-signed owner/approval are refused.
#
# @verify=D100REG.2  the published pack and register check agree with the 111-row seed.
#   Prepared state: the published pack is measured (118 adr rows, no spec-d100, no
#   adr-0042, generated 2026-12-21); check-registers --only adr exits 0 with 1 P1 finding
#   adr_missing_row adr-0042 (recorded honestly, live-pending until the pack refresh) and
#   does not cover SPEC spec-dNN rows, so the missing spec-d100 is recorded honestly as
#   absent; seed_adr_register exits 1 for the same missing row. Negative fixtures: a
#   missing spec-d100 in the pack claimed present or claimed clean, or a 0-finding run
#   claimed, are refused.
#
# Usage: bash scripts/ci/tests/d100_live_register.sh [D100REG.1|D100REG.2]  (no arg runs both)
set -euo pipefail

root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

EVID="docs/evidence/architecture-buildout/d100-register/evidence.json"
ACT="docs/evidence/architecture-buildout/d100-register/prepared-live-act.md"
README="docs/evidence/architecture-buildout/d100-register/README.md"
SPEC="docs/SPEC_V2.md"
PACK="docs/design/data/artefacts.json"

# The design-pack snapshot is a gitignored build output, not committed files. Fail clearly
# rather than letting a clean checkout surface a confusing JSON/FileNotFound error.
require_snapshot() {
  local path missing=()
  for path in "$@"; do
    [ -f "$path" ] || missing+=("$path")
  done
  if [ "${#missing[@]}" -gt 0 ]; then
    echo "d100_live_register: precondition failed: missing design-pack snapshot file(s): ${missing[*]}" >&2
    echo "  This harness reads the materialised design-pack snapshot under docs/design/data (a gitignored build output, absent in a clean checkout)." >&2
    echo "  Materialise it first with 'bash scripts/ci/fetch-design-pack.sh' (the design-pack job does this before running the tests), then re-run." >&2
    exit 1
  fi
}

# validate <evidence.json> <prepared-live-act.md> <README.md> <artefacts.json>
# Validates the prepared D100 evidence pack against the repo source, seed script and pack.
validate() {
  "$py" -I - "$1" "$2" "$3" "$4" "$SPEC" <<'PY'
import importlib.util
import json
import re
import sys
from collections import Counter
from pathlib import Path

evid_path, act_path, readme_path, pack_path, spec_path = sys.argv[1:6]
errors = []


def err(msg):
    errors.append(msg)


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


ev = load(evid_path)
act = Path(act_path).read_text(encoding="utf-8")
readme = Path(readme_path).read_text(encoding="utf-8")
spec = Path(spec_path).read_text(encoding="utf-8")
pack = load(pack_path)

# ── honesty gate: prepared state must not claim a live write ─────────────────────
if ev.get("status") != "prepared-live-pending":
    err(f"evidence status is {ev.get('status')!r}, expected prepared-live-pending")

measured = ev.get("measured") or {}
live = measured.get("live_register") or {}
if live.get("status") != "live-pending" or live.get("fresh_read") != "live-pending":
    err("live_register must be live-pending (no live write or fresh live read ran)")
if live.get("spec_d100_present") is not False:
    err("live_register claims spec-d100 present without a live read-back (invented live row)")

pla = ev.get("prepared_live_act") or {}
if pla.get("status") != "live-pending" or pla.get("executed") is not False:
    err("prepared_live_act must be status=live-pending and executed=false")
command = str(pla.get("command") or "")
if "scripts/seed-adr-register.py" not in command or "--apply" not in command:
    err("prepared_live_act.command must name scripts/seed-adr-register.py --apply")
actions = set(pla.get("actions") or [])
for action in ("decisions.list", "decisions.create", "decisions.update", "decisions.transition"):
    if action not in actions:
        err(f"prepared_live_act.actions does not name {action}")
idem = pla.get("idempotent_rerun") or {}
if idem.get("expected_second_apply") != "created=0 updated=0 unchanged=111 transitions=0":
    err("idempotent re-run expectation must be 'created=0 updated=0 unchanged=111 transitions=0'")
if pla.get("owner_or_approval_written") is not False:
    err("prepared_live_act.owner_or_approval_written must be false (no session-signed approval)")

pr = ev.get("pack_refresh") or {}
if pr.get("status") != "live-pending" or pr.get("executed") is not False:
    err("pack_refresh must be status=live-pending and executed=false")
if "publish-data.sh" not in str(pr.get("command") or ""):
    err("pack_refresh.command must name docs/design/scripts/publish-data.sh")

# Forged owner/approval fields anywhere in the structured evidence.
FORBIDDEN = {
    "approved_by", "approver", "owner_signature", "signed_by", "sro",
    "approval_id", "approval_rows", "approvals",
}


def walk(node, prefix=""):
    if isinstance(node, dict):
        for key, value in node.items():
            if str(key).lower() in FORBIDDEN and value not in (None, False, "", [], {}):
                err(f"forged owner/approval field {prefix}{key}={value!r}")
            walk(value, f"{prefix}{key}.")
    elif isinstance(node, list):
        for idx, item in enumerate(node):
            walk(item, f"{prefix}{idx}.")


walk(ev)

# A signed approval line in the prose pack is also a forgery.
sig_re = re.compile(r"(?im)^\s*(approved_by|approver|owner_signature|signed_by|SRO)\s*[:=]\s*[\"']?\S")
for name, text in (("prepared-live-act.md", act), ("README.md", readme)):
    match = sig_re.search(text)
    if match:
        line_end = text.find("\n", match.start())
        line = text[match.start(): line_end if line_end != -1 else len(text)]
        err(f"{name} carries a signed owner/approval field: {line.strip()!r}")

for needle in ("LIVE-PENDING", "--apply", "decisions.create", "decisions.update",
               "decisions.list", "created=0 updated=0 unchanged=111 transitions=0",
               "publish-data.sh"):
    if needle not in act:
        err(f"prepared-live-act.md omits {needle!r}")

# ── SPEC §15.1 D100 source row and prepared row content/hash ─────────────────────
spec_line = next((l for l in spec.splitlines() if l.startswith("| **D100** |")), None)
if spec_line is None:
    err("docs/SPEC_V2.md §15.1 has no D100 row")
    spec_title = spec_body = ""
else:
    cells = [c.strip() for c in spec_line.strip().strip("|").split("|")]
    if len(cells) < 3:
        err("docs/SPEC_V2.md §15.1 D100 row is not 3 columns")
        spec_title = spec_body = ""
    else:
        spec_title = cells[1].strip("*").strip()
        spec_body = cells[2].strip()
    for token in ("AP-01…AP-33", "01a29265-dc42-7a32-9421-fda93f18518e",
                  "2026-12-19", "01a26a20-e88e-71d6-87b4-8aaacace8015",
                  "old-to-new crosswalk"):
        if token not in spec_line:
            err(f"docs/SPEC_V2.md §15.1 D100 row omits {token!r}")

er = ev.get("d100_source_row") or {}
PINNED = "880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8"
if er.get("key") != "spec-d100":
    err("d100_source_row.key must be spec-d100")
if er.get("status") != "approved":
    err("d100_source_row.status must be approved")
if spec_title and er.get("title") != f"D100 — {spec_title}":
    err("d100_source_row.title differs from SPEC §15.1 D100")
if spec_body and er.get("body") != spec_body:
    err("d100_source_row.body differs from SPEC §15.1 D100 answer")
if er.get("content_sha256") != PINNED:
    err(f"d100_source_row.content_sha256 {er.get('content_sha256')!r} != pinned {PINNED} (hash mismatch)")
meta = er.get("meta") or {}
if meta.get("content_sha256") != er.get("content_sha256"):
    err("d100_source_row.meta.content_sha256 differs from content_sha256")

root = Path(spec_path).resolve().parent.parent
seed_path = root / "scripts" / "seed-adr-register.py"
spec_mod = importlib.util.spec_from_file_location("seed_adr_register", seed_path)
seed_mod = importlib.util.module_from_spec(spec_mod)
sys.modules[spec_mod.name] = seed_mod
spec_mod.loader.exec_module(seed_mod)
register = seed_mod.build_register(root)
if register.errors:
    err(f"seed build_register reports errors: {register.errors[:3]}")
adr_rows = [r for r in register.rows if r.adr_number is not None]
spec_rows = [r for r in register.rows if r.spec_decision is not None and r.adr_number is None]
if len(register.rows) != 111 or len(adr_rows) != 42 or len(spec_rows) != 69:
    err(f"seed expected 111 rows (42 adr + 69 spec), got {len(register.rows)} "
        f"({len(adr_rows)} adr + {len(spec_rows)} spec)")
disp = Counter(r.status for r in register.rows)
if disp.get("approved") != 106 or disp.get("draft") != 4 or disp.get("superseded") != 1:
    err(f"seed dispositions expected approved=106 draft=4 superseded=1, got {dict(sorted(disp.items()))}")
sc = measured.get("seed_check") or {}
if (sc.get("adr_sources") != 42 or sc.get("rows_total") != 111 or sc.get("rows_adr") != 42
        or sc.get("rows_spec") != 69):
    err("evidence measured.seed_check must pin 42 adr sources / 111 rows (42 adr + 69 spec)")
sc_disp = sc.get("dispositions") or {}
if (sc_disp.get("approved") != 106 or sc_disp.get("draft") != 4
        or sc_disp.get("superseded") != 1):
    err("evidence measured.seed_check.dispositions must pin approved=106, draft=4, superseded=1")
seed_row = next((r for r in register.rows if r.key == "spec-d100"), None)
if seed_row is None:
    err("seed has no spec-d100 row")
else:
    for field in ("key", "title", "status", "body"):
        if er.get(field) != getattr(seed_row, field):
            err(f"evidence d100_source_row.{field} differs from the seed row")
    if meta != seed_row.meta:
        err("evidence d100_source_row.meta differs from the seed row meta")

# Recompute the seed content hash from the prepared row's source fields.
decision_title = str(er.get("title") or "")
if decision_title.startswith("D100 — "):
    decision_title = decision_title[len("D100 — "):]
superseded_by = meta.get("superseded_by")
superseded_by = int(str(superseded_by).lstrip("D")) if superseded_by else None
amended_by = [int(str(item).lstrip("D")) for item in meta.get("amended_by", [])]
recomputed = seed_mod.sha256_text(
    "spec-d100", decision_title, er.get("body", ""), er.get("status", "approved"),
    superseded_by, amended_by,
)
if recomputed != er.get("content_sha256"):
    err(f"recomputed content_sha256 {recomputed} != prepared {er.get('content_sha256')} (hash mismatch)")

# ── published pack honesty ───────────────────────────────────────────────────────
rows = pack.get("governed_assets") or []
adr_pack = [r for r in rows if r.get("kind") == "adr"]
present = [r for r in adr_pack if r.get("key") == "spec-d100"]
if present:
    err("published pack now carries spec-d100; the prepared-state harness must be updated "
        "to the live read-back evidence")
if len(adr_pack) != 118:
    err(f"measured published pack adr rows changed: {len(adr_pack)} != 118 (update this prepared harness)")
last_spec = max((str(r.get("key")) for r in adr_pack if str(r.get("key", "")).startswith("spec-d")),
                default=None)
if last_spec != "spec-d99":
    err(f"published pack last spec row is {last_spec!r}, expected spec-d99")

pp = measured.get("published_pack") or {}
if pp.get("spec_d100_present") is not False:
    err("evidence claims published pack has spec-d100 while the pack carries none (missing spec-d100 claimed present)")
if pp.get("spec_d100_status") != "absent":
    err("evidence published_pack.spec_d100_status must be 'absent' in the prepared state")
if pp.get("check_registers_clean_for_d100") is not False:
    err("evidence claims check-registers clean for D100 while spec-d100 is missing from the pack")
if pp.get("adr_0042_missing_row") is not True:
    err("evidence must record the measured adr_0042_missing_row true (live-pending)")
if pp.get("adr_rows") != len(adr_pack):
    err(f"evidence published_pack.adr_rows {pp.get('adr_rows')} != measured {len(adr_pack)}")
if pp.get("governed_assets") != len(rows):
    err(f"evidence published_pack.governed_assets {pp.get('governed_assets')} != measured {len(rows)}")
if pp.get("generated_at") != pack.get("generated_at"):
    err(f"evidence published_pack.generated_at {pp.get('generated_at')!r} != measured {pack.get('generated_at')!r}")
if pp.get("last_spec_key") != last_spec:
    err(f"evidence published_pack.last_spec_key {pp.get('last_spec_key')!r} != measured {last_spec!r}")
if pp.get("check_registers_exit_code") != 0:
    err("evidence must record the measured check-registers exit 0 (with its P1 finding)")
if pp.get("check_registers_findings") != 2:
    err("evidence must record the measured 2 check-registers findings (adr_missing_row adr-0041 and adr-0042)")
finding = pp.get("check_registers_finding") or {}
if finding.get("check") != "adr_missing_row" or finding.get("subject") != "adr-0042":
    err("evidence check_registers_finding must be adr_missing_row adr-0042 (live-pending until pack refresh)")
counts = pp.get("check_registers_counts") or {}
if counts.get("P1") != 2 or counts.get("adr_rows") != len(adr_pack):
    err(f"evidence check_registers_counts must pin P1=2, adr_rows={len(adr_pack)}")
st = measured.get("seed_test_on_pack") or {}
if st.get("exit_code") != 1:
    err("evidence measured.seed_test_on_pack.exit_code must be 1 (adr_missing_row adr-0042, live-pending)")
note = str(pp.get("check_registers_note") or "").lower()
if "does not walk" not in note and "file-backed" not in note:
    err("evidence check_registers_note must state that check-registers covers file-backed ADRs only")

if errors:
    for item in errors:
        print(f"FAIL: {item}", file=sys.stderr)
    raise SystemExit(1)
print("ok: prepared D100 evidence matches SPEC D100, the 111-row seed, and the honest pack state")
PY
}

check_d100reg_1() {
  local out rc tmp

  # Offline seed check: 42 ADR sources, 111 rows (42 adr + 69 spec), approved=106, OK.
  set +e
  out="$("$py" -I scripts/seed-adr-register.py --check 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: D100REG.1 seed --check exited $rc"
    printf '%s\n' "$out"
    fail=1
    return 0
  fi
  for needle in "ADR sources: 42 " "rows: 111 (42 adr + 69 spec)" \
    "dispositions: approved=106, draft=4, in_review=0, superseded=1, archived=0" "check: OK"; do
    if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
      echo "FAIL: D100REG.1 seed --check output missing: $needle"
      fail=1
      return 0
    fi
  done

  if ! validate "$EVID" "$ACT" "$README" "$PACK"; then
    echo "FAIL: D100REG.1 prepared evidence validation failed"
    fail=1
    return 0
  fi

  tmp="$(mktemp -d "${TMPDIR:-/tmp}/d100reg1.XXXXXX")"

  # Negative 1: an invented live row claimed present (no live write or read-back ran).
  "$py" -I - "$EVID" "$tmp/invented-live.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
live = ev["measured"]["live_register"]
live["status"] = "present"
live["spec_d100_present"] = True
live["fresh_read"] = "present"
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/invented-live.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.1 accepted an invented live row claimed present"
    fail=1
  fi

  # Negative 2: a hash mismatch between the prepared row and the D100 source digest.
  "$py" -I - "$EVID" "$tmp/hash-mismatch.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
bad = "0" * 64
ev["d100_source_row"]["content_sha256"] = bad
ev["d100_source_row"]["meta"]["content_sha256"] = bad
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/hash-mismatch.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.1 accepted a content hash mismatch"
    fail=1
  fi

  # Negative 3: a session-signed owner/approval field (JSON and prose).
  "$py" -I - "$EVID" "$tmp/forged-approval.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["prepared_live_act"]["approved_by"] = "claude-session-17"
ev["prepared_live_act"]["approval_rows"] = [{"approver": "claude-session-17"}]
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/forged-approval.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.1 accepted a session-signed owner/approval field"
    fail=1
  fi
  cp "$ACT" "$tmp/forged-act.md"
  printf '\napproved_by: claude-session-17\n' >>"$tmp/forged-act.md"
  if validate "$EVID" "$tmp/forged-act.md" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.1 accepted a session-signed owner/approval line in prose"
    fail=1
  fi

  rm -rf "$tmp"

  if [ "$fail" -eq 0 ]; then
    echo "ok: D100REG.1 SPEC D100 source row + prepared row hash, 111-row seed (42 adr + 69 spec, approved 106), prepared --apply act (decisions.*) and idempotent re-run; invented live row, hash mismatch and forged approval refused; live row live-pending"
  fi
}

check_d100reg_2() {
  local out rc tmp

  # The register check over the published pack: exit 0 with the one measured P1 finding
  # adr_missing_row adr-0041 and adr-0042 (the 111-row seed includes both; the pack is the 118-row
  # 2026-12-21 snapshot), 118 adr rows, no content mismatch.
  set +e
  out="$("$py" -I scripts/check-registers.py --snapshot docs/design/data --only adr 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: D100REG.2 check-registers --only adr exited $rc"
    printf '%s\n' "$out"
    fail=1
    return 0
  fi
  for needle in '"findings": 2' '"adr_rows": 118' '"check": "adr_missing_row"' '"subject": "adr-0042"' '"subject": "adr-0041"'; do
    if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
      echo "FAIL: D100REG.2 check-registers output missing: $needle"
      fail=1
      return 0
    fi
  done
  if printf '%s\n' "$out" | grep -qE "adr_content_mismatch"; then
    echo "FAIL: D100REG.2 check-registers reported an adr_content_mismatch"
    fail=1
    return 0
  fi

  # The seed test is honestly red on the 118-row published pack until the live seed + pack
  # refresh run (adr_missing_row adr-0042); a green run means the pack was refreshed and this
  # prepared-state harness must be updated to the live read-back evidence.
  set +e
  out="$(bash scripts/ci/tests/seed_adr_register.sh docs/design/data 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    echo "FAIL: D100REG.2 seed_adr_register.sh docs/design/data now exits 0 (pack refreshed?); update this prepared harness to the live read-back evidence"
    fail=1
    return 0
  fi
  if [ "$rc" -ne 1 ]; then
    echo "FAIL: D100REG.2 seed_adr_register.sh docs/design/data exited $rc (expected 1 live-pending)"
    printf '%s\n' "$out"
    fail=1
    return 0
  fi
  for needle in "adr_missing_row" "adr-0041" "adr-0042"; do
    if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
      echo "FAIL: D100REG.2 seed_adr_register.sh failure does not name $needle"
      fail=1
      return 0
    fi
  done

  if ! validate "$EVID" "$ACT" "$README" "$PACK"; then
    echo "FAIL: D100REG.2 prepared pack evidence validation failed"
    fail=1
    return 0
  fi

  tmp="$(mktemp -d "${TMPDIR:-/tmp}/d100reg2.XXXXXX")"

  # Negative 1: a missing spec-d100 in the pack claimed present.
  "$py" -I - "$EVID" "$tmp/claimed-present.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
pp = ev["measured"]["published_pack"]
pp["spec_d100_present"] = True
pp["spec_d100_status"] = "present"
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-present.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted spec-d100 claimed present while the pack lacks it"
    fail=1
  fi

  # Negative 2: a missing spec-d100 in the pack claimed clean for D100 by check-registers.
  "$py" -I - "$EVID" "$tmp/claimed-clean.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["measured"]["published_pack"]["check_registers_clean_for_d100"] = True
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-clean.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted check-registers claimed clean for D100 while spec-d100 is missing"
    fail=1
  fi

  # Negative 3: the measured 1 finding claimed as 0 findings.
  "$py" -I - "$EVID" "$tmp/claimed-zero.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["measured"]["published_pack"]["check_registers_findings"] = 0
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-zero.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted a 0-finding check-registers claim while 1 finding is measured"
    fail=1
  fi

  rm -rf "$tmp"

  if [ "$fail" -eq 0 ]; then
    echo "ok: D100REG.2 pack measured 118 adr rows, check-registers exit 0 / 2 P1 findings adr_missing_row adr-0041 and adr_missing_row adr-0042 (file-backed ADRs only), spec-d100 honestly absent, seed test exit 1 live-pending + pack refresh live-pending; missing-row-clean and 0-finding fixtures refused"
  fi
}

if [ "$#" -gt 1 ]; then
  echo "usage: bash scripts/ci/tests/d100_live_register.sh [D100REG.1|D100REG.2]" >&2
  exit 2
fi

fail=0
case "${1:-}" in
  D100REG.1)
    require_snapshot "$PACK"
    check_d100reg_1
    ;;
  D100REG.2)
    require_snapshot "$PACK" docs/design/data/msp.json docs/design/data/architecture.json
    check_d100reg_2
    ;;
  "")
    require_snapshot "$PACK" docs/design/data/msp.json docs/design/data/architecture.json
    check_d100reg_1
    check_d100reg_2
    ;;
  *) echo "usage: bash scripts/ci/tests/d100_live_register.sh [D100REG.1|D100REG.2]" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "d100_live_register: FAIL" >&2
  exit 1
fi
exit 0
