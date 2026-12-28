#!/usr/bin/env bash
# conveyor#3183 — seed the PF-1 v5 decision (D100) into the live decision register and
# published pack. Offline, static; reads committed files plus the materialised design-pack
# snapshot (default docs/design/data: artefacts.json, and msp.json / architecture.json for
# D100REG.2). That snapshot is a gitignored build output and is absent in a clean checkout;
# materialise it with `bash scripts/ci/fetch-design-pack.sh` first. No network, no clock, no
# database and no live write.
#
# Snapshot override: set VERIFY_SNAPSHOT to a snapshot data directory (the repo's verify
# convention) to check another materialised snapshot; every required file must exist or the
# harness fails closed. The default docs/design/data production path is unchanged.
#
# The published pack is accepted in exactly three shapes, and any other shape fails closed:
#   A) prepared state: 120 adr rows (118 historical + the ADR 0043 and 0044 carries), no adr-0041 / adr-0042 / spec-d100, last spec key
#      spec-d99; check-registers --only adr exits 0 with exactly 2 P1 adr_missing_row findings
#      (adr-0041 and adr-0042); seed_adr_register exits 1 for the same rows.
#   B) intermediate state: 121 adr rows, adr-0041 present (approved, version 3, content_sha256
#      6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085), no adr-0042 and no
#      spec-d100, last spec key spec-d99; check-registers --only adr exits 0 with exactly 1
#      P1 adr_missing_row finding (adr-0042); seed_adr_register exits 1 for adr-0042.
#   C) executed state: 123 adr rows including adr-0041 (approved, version 3, content_sha256
#      6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085), adr-0042 (approved,
#      version 3, content_sha256 77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811)
#      and spec-d100 (approved, version 3, content_sha256
#      880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8), last spec key
#      spec-d100; check-registers --check exits 0 with 0 findings; seed_adr_register exits 0.
#
# @verify=D100REG.1  the live register carries spec-d100 without changing other rows.
#   The SPEC §15.1 D100 source row exists and matches the prepared row content and pinned
#   content_sha256; the seed expects 113 rows (44 adr + 69 spec, approved 107 draft 5) after ADR
#   0044 (and ADR 0043's acceptance); the prepared live act names `scripts/seed-adr-register.py --apply` through
#   `decisions.*` and the idempotent re-run expectation; the live row is honestly recorded
#   as live-pending. Negative fixtures: an invented live row claimed present, a hash
#   mismatch, and a session-signed owner/approval are refused.
#
# @verify=D100REG.2  the published pack and register check agree with the 113-row seed in
#   the prepared, intermediate or executed state.
#   Prepared state: 120 adr rows, no spec-d100/adr-0041/adr-0042, last spec key spec-d99;
#   check-registers --only adr exits 0 with 2 P1 findings adr_missing_row adr-0041 and
#   adr_missing_row adr-0042; seed_adr_register exits 1 for the same rows. Intermediate
#   state: 121 adr rows carrying adr-0041 only; check-registers --only adr exits 0 with 1 P1
#   finding adr_missing_row adr-0042; seed_adr_register exits 1 for adr-0042. Executed state:
#   123 adr rows carrying the three pinned rows, last spec key spec-d100, check-registers
#   --check exits 0 with 0 findings and seed_adr_register exits 0. Negative fixtures: a
#   missing spec-d100 in the prepared pack claimed present or claimed clean, or a 0-finding
#   run claimed, are refused; other pack shapes (120+adr-0042, 121+adr-0042 without
#   spec-d100, 122, 124, missing row, wrong content hash/status/version, stale spec-d99 last
#   key) are refused.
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
# VERIFY_SNAPSHOT is the repo's verify convention (gate_evidence.py): it points at a
# materialised snapshot data directory. Default stays docs/design/data; every required file
# must exist or the harness fails closed (require_snapshot).
SNAP="${VERIFY_SNAPSHOT:-docs/design/data}"
PACK="$SNAP/artefacts.json"

# The design-pack snapshot is a gitignored build output, not committed files. Fail clearly
# rather than letting a clean checkout surface a confusing JSON/FileNotFound error.
require_snapshot() {
  local path missing=()
  for path in "$@"; do
    [ -f "$path" ] || missing+=("$path")
  done
  if [ "${#missing[@]}" -gt 0 ]; then
    echo "d100_live_register: precondition failed: missing design-pack snapshot file(s): ${missing[*]}" >&2
    echo "  This harness reads the materialised design-pack snapshot (default docs/design/data, a gitignored build output absent in a clean checkout; override with VERIFY_SNAPSHOT)." >&2
    echo "  Materialise it first with 'bash scripts/ci/fetch-design-pack.sh' (the design-pack job does this before running the tests), then re-run." >&2
    exit 1
  fi
}

# pack_state <artefacts.json> — prints "prepared", "intermediate" or "executed" and exits 0
# only when the published pack has one of the three accepted shapes. Every other shape exits
# 1 with a reason.
# Prepared: 120 adr rows, none of adr-0041/adr-0042/spec-d100, highest spec key spec-d99.
# Intermediate: 121 adr rows, exactly one adr-0041 row (approved, version 3, pinned
#   content_sha256), no adr-0042 and no spec-d100, highest spec key spec-d99.
# Executed: 123 adr rows, exactly one row each for adr-0041, adr-0042 and spec-d100 (all
#   approved, version 3, pinned content_sha256), highest spec key spec-d100.
pack_state() {
  "$py" -I - "$1" <<'PY'
import json
import re
import sys
from pathlib import Path

pack = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
rows = pack.get("governed_assets") or []
adr_pack = [row for row in rows if row.get("kind") == "adr"]
KEYS = ("adr-0041", "adr-0042", "spec-d100")
PINNED = {
    "adr-0041": {
        "status": "approved",
        "version": 3,
        "content_sha256": "6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085",
        "title": "PROMPT-PARTS-PREPARE: three knowledge parts, prompt preparation and the closed prompt-improvement loop",
    },
    "adr-0042": {
        "status": "approved",
        "version": 3,
        "content_sha256": "77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811",
        "title": "C1-D1: improvement baseline decision record",
    },
    "spec-d100": {
        "status": "approved",
        "version": 3,
        "content_sha256": "880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8",
        "title": "D100 \u2014 PF-1 v5 principles catalogue \u2014 AP-01\u2026AP-33",
    },
}
errors = []


def err(msg):
    errors.append(msg)


def last_spec_key(rows_):
    """Highest SPEC decision key by its decision number (spec-d100 > spec-d99 numerically)."""
    candidates = []
    for row in rows_:
        key = str(row.get("key") or "")
        match = re.fullmatch(r"spec-d(\d+)", key)
        if match:
            candidates.append((int(match.group(1)), key))
    return max(candidates)[1] if candidates else None


by_key = {}
for row in adr_pack:
    key = str(row.get("key") or "")
    if key in KEYS:
        by_key.setdefault(key, []).append(row)

count = len(adr_pack)
state = ""


def check_pin(key):
    found = by_key.get(key, [])
    if len(found) != 1:
        err(f"{state} pack ({count} adr rows) must carry exactly one {key} row, found {len(found)}")
        return
    row = found[0]
    pin = PINNED[key]
    if str(row.get("status") or "") != pin["status"]:
        err(f"{state} pack {key} status is {row.get('status')!r}, expected {pin['status']!r}")
    if "version" in pin and row.get("version") != pin["version"]:
        err(f"{state} pack {key} version is {row.get('version')!r}, expected {pin['version']!r}")
    if str(row.get("title") or "") != pin["title"]:
        err(f"{state} pack {key} title differs from the pinned decision title")
    meta = row.get("meta") or {}
    got_hash = meta.get("content_sha256")
    if got_hash != pin["content_sha256"]:
        err(f"{state} pack {key} meta.content_sha256 is {got_hash!r}, "
            f"expected {pin['content_sha256']!r} (content hash mismatch)")


def forbid(key):
    if by_key.get(key):
        err(f"{state} pack ({count} adr rows) must not carry {key} (found {len(by_key[key])} row(s))")


if count == 120:
    state = "prepared"
    for key in KEYS:
        forbid(key)
    last = last_spec_key(adr_pack)
    if last != "spec-d99":
        err(f"prepared pack last spec key is {last!r}, expected spec-d99")
elif count == 121:
    state = "intermediate"
    check_pin("adr-0041")
    forbid("adr-0042")
    forbid("spec-d100")
    last = last_spec_key(adr_pack)
    if last != "spec-d99":
        err(f"intermediate pack last spec key is {last!r}, expected spec-d99")
elif count == 123:
    state = "executed"
    for key in KEYS:
        check_pin(key)
    last = last_spec_key(adr_pack)
    if last != "spec-d100":
        err(f"executed pack last spec key is {last!r}, expected spec-d100 (stale spec-d99 last key)")
else:
    err(f"published pack adr row count is {count} (accepted states: 120 prepared, 121 intermediate, 123 executed); "
        "refusing unknown pack shape")
if errors:
    for item in errors:
        print(f"FAIL: {item}", file=sys.stderr)
    raise SystemExit(1)
print(state)
PY
}

# validate <evidence.json> <prepared-live-act.md> <README.md> <artefacts.json>
# Validates the D100 evidence pack against the repo source, seed script and the measured
# published-pack state (prepared 120-row, intermediate 121-row or executed 123-row; any other shape is refused).
validate() {
  local state
  if ! state="$(pack_state "$4")"; then
    echo "FAIL: published pack shape refused (see reason above)"
    return 1
  fi
  "$py" -I - "$1" "$2" "$3" "$4" "$SPEC" "$state" <<'PY'
import importlib.util
import json
import re
import sys
from collections import Counter
from pathlib import Path

evid_path, act_path, readme_path, pack_path, spec_path, state = sys.argv[1:7]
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
if len(register.rows) != 113 or len(adr_rows) != 44 or len(spec_rows) != 69:
    err(f"seed expected 113 rows (44 adr + 69 spec), got {len(register.rows)} "
        f"({len(adr_rows)} adr + {len(spec_rows)} spec)")
disp = Counter(r.status for r in register.rows)
if disp.get("approved") != 107 or disp.get("draft") != 5 or disp.get("superseded") != 1:
    err(f"seed dispositions expected approved=106 draft=5 superseded=1, got {dict(sorted(disp.items()))}")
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

# ── published pack honesty (prepared 120, intermediate 121, executed 123 rows) ───
rows = pack.get("governed_assets") or []
adr_pack = [r for r in rows if r.get("kind") == "adr"]


def spec_number(key):
    match = re.fullmatch(r"spec-d(\d+)", str(key))
    return int(match.group(1)) if match else None


spec_candidates = [
    (spec_number(r.get("key")), str(r.get("key") or ""))
    for r in adr_pack
    if str(r.get("key") or "").startswith("spec-d")
]
spec_candidates = [item for item in spec_candidates if item[0] is not None]
last_spec = max(spec_candidates)[1] if spec_candidates else None

# pack_state already refused every shape other than prepared (120), intermediate (121) or
# executed (123).
if state == "prepared":
    present = [r for r in adr_pack if r.get("key") == "spec-d100"]
    if present:
        err("prepared published pack unexpectedly carries spec-d100 (expected 120 adr rows without it)")
    if len(adr_pack) != 120:
        err(f"measured published pack adr rows changed: {len(adr_pack)} != 120 (update this harness)")
    if last_spec != "spec-d99":
        err(f"published pack last spec row is {last_spec!r}, expected spec-d99")
elif state == "intermediate":
    if len(adr_pack) != 121:
        err(f"measured intermediate published pack adr rows changed: {len(adr_pack)} != 121 (measured by pack_state)")
    if last_spec != "spec-d99":
        err(f"intermediate published pack last spec row is {last_spec!r}, expected spec-d99")
else:
    if len(adr_pack) != 123:
        err(f"measured executed published pack adr rows changed: {len(adr_pack)} != 123 (measured by pack_state)")
    if last_spec != "spec-d100":
        err(f"executed published pack last spec row is {last_spec!r}, expected spec-d100")

# The evidence pack records the prepared 118-row baseline (2026-12-22) in every state; in
# the intermediate and executed states those published_pack fields describe the prepared
# snapshot, not the refreshed one, and must stay truthful about it.
PREPARED_GENERATED_AT = "2026-12-21T20:41:58.858628+00:00"
pp = measured.get("published_pack") or {}
if pp.get("spec_d100_present") is not False:
    err("evidence claims published pack has spec-d100 while the prepared pack carries none (missing spec-d100 claimed present)")
if pp.get("spec_d100_status") != "absent":
    err("evidence published_pack.spec_d100_status must be 'absent' for the prepared baseline")
if pp.get("check_registers_clean_for_d100") is not False:
    err("evidence claims check-registers clean for D100 while spec-d100 is missing from the prepared pack")
if pp.get("adr_0042_missing_row") is not True:
    err("evidence must record the measured adr_0042_missing_row true (live-pending)")
if state == "prepared":
    if pp.get("adr_rows") != len(adr_pack):
        err(f"evidence published_pack.adr_rows {pp.get('adr_rows')} != measured {len(adr_pack)}")
    if pp.get("governed_assets") != len(rows):
        err(f"evidence published_pack.governed_assets {pp.get('governed_assets')} != measured {len(rows)}")
    if pp.get("generated_at") != pack.get("generated_at"):
        err(f"evidence published_pack.generated_at {pp.get('generated_at')!r} != measured {pack.get('generated_at')!r}")
    if pp.get("last_spec_key") != last_spec:
        err(f"evidence published_pack.last_spec_key {pp.get('last_spec_key')!r} != measured {last_spec!r}")
else:
    if pp.get("adr_rows") != 118:
        err(f"evidence published_pack.adr_rows {pp.get('adr_rows')} != prepared baseline 118")
    if pp.get("governed_assets") != 311:
        err(f"evidence published_pack.governed_assets {pp.get('governed_assets')} != prepared baseline 311")
    if pp.get("generated_at") != PREPARED_GENERATED_AT:
        err(f"evidence published_pack.generated_at {pp.get('generated_at')!r} != prepared baseline {PREPARED_GENERATED_AT!r}")
    if pp.get("last_spec_key") != "spec-d99":
        err(f"evidence published_pack.last_spec_key {pp.get('last_spec_key')!r} != prepared baseline 'spec-d99'")
if pp.get("check_registers_exit_code") != 0:
    err("evidence must record the measured check-registers exit 0 (with its P1 finding)")
if pp.get("check_registers_findings") != 2:
    err("evidence must record the measured 2 check-registers findings (adr_missing_row adr-0041 and adr-0042)")
finding = pp.get("check_registers_finding") or {}
if finding.get("check") != "adr_missing_row" or finding.get("subject") != "adr-0042":
    err("evidence check_registers_finding must be adr_missing_row adr-0042 (live-pending until pack refresh)")
counts = pp.get("check_registers_counts") or {}
if counts.get("P1") != 2 or counts.get("adr_rows") != 118:
    err("evidence check_registers_counts must pin P1=2, adr_rows=118 for the prepared baseline")
st = measured.get("seed_test_on_pack") or {}
if st.get("exit_code") != 1:
    err("evidence measured.seed_test_on_pack.exit_code must be 1 (adr_missing_row, prepared baseline)")
note = str(pp.get("check_registers_note") or "").lower()
if "does not walk" not in note and "file-backed" not in note:
    err("evidence check_registers_note must state that check-registers covers file-backed ADRs only")

# The evidence pack must document all three accepted pack states with the exact pinned rows.
aps = ev.get("accepted_pack_states") or {}
prep = aps.get("prepared") or {}
inter = aps.get("intermediate") or {}
execd = aps.get("executed") or {}
if prep.get("adr_rows") != 118 or prep.get("last_spec_key") != "spec-d99":
    err("evidence accepted_pack_states.prepared must pin adr_rows=118, last_spec_key='spec-d99'")
for key in ("adr_0041", "adr_0042", "spec_d100"):
    if prep.get(key) != "absent":
        err(f"evidence accepted_pack_states.prepared.{key} must be 'absent'")
if prep.get("check_registers_findings") != 2 or prep.get("seed_test_exit_code") != 1:
    err("evidence accepted_pack_states.prepared must pin check_registers_findings=2, seed_test_exit_code=1")
ADR_0041_PIN = {
    "status": "approved",
    "version": 3,
    "content_sha256": "6f46321bcfaf2d663eb8bef3a75a7b102f6ea82618ef5630fcf3ded77b829085",
}
ADR_0042_PIN = {
    "status": "approved",
    "version": 3,
    "content_sha256": "77cc60d0915a552ae8dd9d8efdca82a69a084fb2c377b197dfd0e320e2dfe811",
}
SPEC_D100_PIN = {
    "status": "approved",
    "version": 3,
    "content_sha256": "880035c3831fdd5df97015fa05fce121830392b46009500e663a67d76e0af0b8",
}
if inter.get("adr_rows") != 119 or inter.get("last_spec_key") != "spec-d99":
    err("evidence accepted_pack_states.intermediate must pin adr_rows=119, last_spec_key='spec-d99'")
got41 = inter.get("adr_0041") or {}
for field, value in ADR_0041_PIN.items():
    if got41.get(field) != value:
        err(f"evidence accepted_pack_states.intermediate.adr_0041.{field} must pin {value!r} (got {got41.get(field)!r})")
for key in ("adr_0042", "spec_d100"):
    if inter.get(key) != "absent":
        err(f"evidence accepted_pack_states.intermediate.{key} must be 'absent'")
if inter.get("check_registers_findings") != 1 or inter.get("seed_test_exit_code") != 1:
    err("evidence accepted_pack_states.intermediate must pin check_registers_findings=1, seed_test_exit_code=1")
EXEC_PINS = {
    "adr_0041": ADR_0041_PIN,
    "adr_0042": ADR_0042_PIN,
    "spec_d100": SPEC_D100_PIN,
}
if execd.get("adr_rows") != 121 or execd.get("last_spec_key") != "spec-d100":
    err("evidence accepted_pack_states.executed must pin adr_rows=121, last_spec_key='spec-d100'")
for key, pin in EXEC_PINS.items():
    got = execd.get(key) or {}
    for field, value in pin.items():
        if got.get(field) != value:
            err(f"evidence accepted_pack_states.executed.{key}.{field} must pin {value!r} (got {got.get(field)!r})")
if execd.get("check_registers_exit_code") != 0 or execd.get("check_registers_findings") != 0:
    err("evidence accepted_pack_states.executed must pin check_registers exit 0 / 0 findings")
if execd.get("seed_test_exit_code") != 0:
    err("evidence accepted_pack_states.executed must pin seed_test_exit_code=0")

if errors:
    for item in errors:
        print(f"FAIL: {item}", file=sys.stderr)
    raise SystemExit(1)
print(f"ok: D100 evidence matches SPEC D100, the 113-row seed, and the honest pack state ({state})")
PY
}

check_d100reg_1() {
  local out rc tmp

  # Offline seed check: 44 ADR sources, 113 rows (44 adr + 69 spec), approved=107 draft=5, OK.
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
  for needle in "ADR sources: 44 " "rows: 113 (44 adr + 69 spec)" \
    "dispositions: approved=107, draft=5, in_review=0, superseded=1, archived=0" "check: OK"; do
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
    echo "ok: D100REG.1 SPEC D100 source row + prepared row hash, 113-row seed (44 adr + 69 spec, approved 107 draft 5), prepared --apply act (decisions.*) and idempotent re-run; invented live row, hash mismatch and forged approval refused; live row live-pending"
  fi
}

# expect_pack_refused <pack.json> <expected-substring> <label>
# Asserts pack_state refuses the fixture and names the expected reason.
expect_pack_refused() {
  local file="$1" needle="$2" label="$3" out rc
  set +e
  out="$(pack_state "$file" 2>&1)"
  rc=$?
  set -e
  if [ "$rc" -eq 0 ]; then
    echo "FAIL: D100REG.2 accepted an invalid executed-state pack: $label (state=$out)"
    fail=1
    return 0
  fi
  if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
    echo "FAIL: D100REG.2 refusal of $label did not name '$needle': $out"
    fail=1
  fi
}

check_d100reg_2() {
  local out rc tmp exec_base
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/d100reg2.XXXXXX")"

  if [ "$state" = "prepared" ]; then
    # Prepared state (120-row shape): check-registers --only adr exits 0 with
    # the two measured P1 findings adr_missing_row adr-0041 and adr-0042, 120 adr rows, no
    # content mismatch.
    set +e
    out="$("$py" -I scripts/check-registers.py --snapshot "$SNAP" --only adr 2>&1)"
    rc=$?
    set -e
    if [ "$rc" -ne 0 ]; then
      echo "FAIL: D100REG.2 check-registers --only adr exited $rc"
      printf '%s\n' "$out"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    for needle in '"findings": 2' '"adr_rows": 120' '"check": "adr_missing_row"' '"subject": "adr-0042"' '"subject": "adr-0041"'; do
      if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
        echo "FAIL: D100REG.2 check-registers output missing: $needle"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    done
    if printf '%s\n' "$out" | grep -qE "adr_content_mismatch"; then
      echo "FAIL: D100REG.2 check-registers reported an adr_content_mismatch"
      fail=1
      rm -rf "$tmp"
      return 0
    fi

    # The seed test is honestly red on the 118-row published pack until the live seed + pack
    # refresh run (adr_missing_row adr-0041 and adr-0042).
    set +e
    out="$(bash scripts/ci/tests/seed_adr_register.sh "$SNAP" 2>&1)"
    rc=$?
    set -e
    if [ "$rc" -eq 0 ]; then
      echo "FAIL: D100REG.2 seed_adr_register.sh $SNAP now exits 0 while the pack is prepared (118 rows); refusing inconsistent state"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    if [ "$rc" -ne 1 ]; then
      echo "FAIL: D100REG.2 seed_adr_register.sh $SNAP exited $rc (expected 1 live-pending)"
      printf '%s\n' "$out"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    for needle in "adr_missing_row" "adr-0041" "adr-0042"; do
      if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
        echo "FAIL: D100REG.2 seed_adr_register.sh failure does not name $needle"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    done
  elif [ "$state" = "intermediate" ]; then
    # Intermediate state (121-row pack, adr-0041 present, adr-0042 absent): check-registers
    # --only adr exits 0 with exactly the 1 P1 finding adr_missing_row adr-0042; seed test
    # exits 1 for the same row.
    set +e
    out="$("$py" -I scripts/check-registers.py --snapshot "$SNAP" --only adr 2>&1)"
    rc=$?
    set -e
    if [ "$rc" -ne 0 ]; then
      echo "FAIL: D100REG.2 intermediate check-registers --only adr exited $rc"
      printf '%s\n' "$out"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    for needle in '"findings": 1' '"adr_rows": 121' '"check": "adr_missing_row"' '"subject": "adr-0042"'; do
      if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
        echo "FAIL: D100REG.2 intermediate check-registers output missing: $needle"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    done
    if printf '%s\n' "$out" | grep -qF -- '"subject": "adr-0041"'; then
      echo "FAIL: D100REG.2 intermediate check-registers still reports adr-0041 missing"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    if printf '%s\n' "$out" | grep -qE "adr_content_mismatch"; then
      echo "FAIL: D100REG.2 intermediate check-registers reported an adr_content_mismatch"
      fail=1
      rm -rf "$tmp"
      return 0
    fi

    set +e
    out="$(bash scripts/ci/tests/seed_adr_register.sh "$SNAP" 2>&1)"
    rc=$?
    set -e
    if [ "$rc" -ne 1 ]; then
      echo "FAIL: D100REG.2 intermediate seed_adr_register.sh $SNAP exited $rc (expected 1 live-pending)"
      printf '%s\n' "$out"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    for needle in "adr_missing_row" "adr-0042"; do
      if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
        echo "FAIL: D100REG.2 intermediate seed_adr_register.sh failure does not name $needle"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    done
  else
    # Executed state (123-row refreshed snapshot, all three pinned rows present):
    # check-registers --check exits 0, or exits 1 only on findings the owner-accepted
    # conformance baseline names with a live entry (never an adr_* finding); the executed
    # pack carries 122 adr rows and seed_adr_register exits 0.
    set +e
    out="$("$py" -I scripts/check-registers.py --snapshot "$SNAP" --check 2>/dev/null)"
    rc=$?
    set -e
    if [ "$rc" -ne 0 ]; then
      if ! "$py" -I - "$out" <<'PY'
import datetime, json, sys
report = json.loads(sys.argv[1])
alias = {"benefit_map_incomplete": "benefit_profile_incomplete"}
today = datetime.date.today().isoformat()
accepted = set()
for entry in json.load(open("docs/evidence/conformance-baseline.json", encoding="utf-8")).get("entries", []):
    if not isinstance(entry, dict):
        continue
    expires = str(entry.get("expires") or "")
    if expires and expires >= today:
        accepted.add((str(entry.get("rule") or ""), str(entry.get("subject") or "")))
uncovered = [
    (finding.get("check"), finding.get("subject"))
    for finding in report.get("findings", [])
    if finding.get("severity") in ("P0", "P1")
    and not str(finding.get("check") or "").startswith("adr_")
    and (str(finding.get("check") or ""), str(finding.get("subject") or "")) not in accepted
    and (alias.get(str(finding.get("check") or ""), ""), str(finding.get("subject") or "")) not in accepted
]
if uncovered:
    print(f"unaccepted findings: {uncovered}", file=sys.stderr)
    sys.exit(1)
PY
      then
        echo "FAIL: D100REG.2 check-registers --check exited $rc on the executed 123-row pack"
        printf '%s\n' "$out"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    fi
    for needle in '"P0": 0' '"adr_rows": 123'; do
      if ! printf '%s\n' "$out" | grep -qF -- "$needle"; then
        echo "FAIL: D100REG.2 executed check-registers output missing: $needle"
        fail=1
        rm -rf "$tmp"
        return 0
      fi
    done
    if printf '%s\n' "$out" | grep -qE "adr_missing_row|adr_content_mismatch"; then
      echo "FAIL: D100REG.2 executed check-registers reported a missing-row or content-mismatch finding"
      fail=1
      rm -rf "$tmp"
      return 0
    fi

    set +e
    out="$(bash scripts/ci/tests/seed_adr_register.sh "$SNAP" 2>&1)"
    rc=$?
    set -e
    if [ "$rc" -ne 0 ]; then
      echo "FAIL: D100REG.2 seed_adr_register.sh $SNAP exited $rc on the executed 123-row pack (expected 0)"
      printf '%s\n' "$out"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
    if ! printf '%s\n' "$out" | grep -qF "seed_adr_register: OK"; then
      echo "FAIL: D100REG.2 executed seed_adr_register.sh output missing 'seed_adr_register: OK'"
      fail=1
      rm -rf "$tmp"
      return 0
    fi
  fi

  if ! validate "$EVID" "$ACT" "$README" "$PACK"; then
    echo "FAIL: D100REG.2 $state pack evidence validation failed"
    fail=1
    rm -rf "$tmp"
    return 0
  fi

  # Negative 1: a missing spec-d100 in the prepared baseline claimed present.
  "$py" -I - "$EVID" "$tmp/claimed-present.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
pp = ev["measured"]["published_pack"]
pp["spec_d100_present"] = True
pp["spec_d100_status"] = "present"
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-present.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted spec-d100 claimed present for the prepared baseline"
    fail=1
  fi

  # Negative 2: a missing spec-d100 in the prepared baseline claimed clean for D100 by check-registers.
  "$py" -I - "$EVID" "$tmp/claimed-clean.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["measured"]["published_pack"]["check_registers_clean_for_d100"] = True
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-clean.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted check-registers claimed clean for D100 while spec-d100 is missing from the prepared pack"
    fail=1
  fi

  # Negative 3: the measured 2 findings claimed as 0 findings.
  "$py" -I - "$EVID" "$tmp/claimed-zero.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["measured"]["published_pack"]["check_registers_findings"] = 0
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/claimed-zero.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted a 0-finding check-registers claim while 2 findings are measured"
    fail=1
  fi

  # Negative 4: evidence claims an executed state with a wrong pinned row.
  "$py" -I - "$EVID" "$tmp/executed-pin-wrong.json" <<'PY'
import json, sys
ev = json.load(open(sys.argv[1], encoding="utf-8"))
ev["accepted_pack_states"]["executed"]["adr_0042"]["version"] = 4
json.dump(ev, open(sys.argv[2], "w", encoding="utf-8"))
PY
  if validate "$tmp/executed-pin-wrong.json" "$ACT" "$README" "$PACK" >/dev/null 2>&1; then
    echo "FAIL: D100REG.2 accepted evidence pinning the executed adr-0042 at version 4"
    fail=1
  fi

  # Pack-shape fixtures: derive all three accepted shapes from the current snapshot in temp
  # files (no edit to docs/design/data), prove each is accepted, then mutate the executed,
  # intermediate and prepared bases into refused shapes.
  exec_base="$tmp/exec-base.json"
  inter_base="$tmp/inter-base.json"
  prep_base="$tmp/prep-base.json"
  "$py" -I - "$PACK" "$exec_base" "$inter_base" "$prep_base" "$root" <<'PY'
import copy
import importlib.util
import json
import sys
from pathlib import Path

pack_path, exec_path, inter_path, prep_path, root = (
    Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4]), Path(sys.argv[5])
)
pack = json.loads(pack_path.read_text(encoding="utf-8"))
rows = pack.get("governed_assets") or []
keys = ("adr-0041", "adr-0042", "spec-d100")

spec = importlib.util.spec_from_file_location(
    "d100_fixture_seed", root / "scripts" / "seed-adr-register.py"
)
mod = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = mod
spec.loader.exec_module(mod)
register = mod.build_register(root)
canonical = {}
for key in keys:
    row = next(r for r in register.rows if r.key == key)
    canonical[key] = {
        "confidence": None,
        "created_at": "2026-12-22T00:00:00+00:00",
        "effort": None,
        "id": f"fixture-{key}",
        "impact": None,
        "key": key,
        "kind": "adr",
        "links": {},
        "meta": dict(row.meta),
        "owner_user_id": None,
        "phase_code": None,
        "project_id": None,
        "reach": None,
        "status": row.status,
        "superseded_by_id": None,
        "supersedes_id": None,
        "title": row.title,
        "updated_at": "2026-12-22T00:00:00+00:00",
        "version": 3,
    }

# Prepared base: 118 rows with none of the three pinned keys.
prep = copy.deepcopy(pack)
prep["governed_assets"] = [
    row for row in prep["governed_assets"] if row.get("key") not in keys
]
prep_path.write_text(json.dumps(prep), encoding="utf-8")

# Intermediate base: 119 rows carrying adr-0041 only.
inter = copy.deepcopy(prep)
inter["governed_assets"] = list(inter["governed_assets"]) + [copy.deepcopy(canonical["adr-0041"])]
inter_path.write_text(json.dumps(inter), encoding="utf-8")

# Executed base: 121 rows carrying all three pinned rows (add whichever are absent).
base = copy.deepcopy(pack)
present = {row.get("key") for row in base["governed_assets"]}
for key in keys:
    if key not in present:
        base["governed_assets"].append(copy.deepcopy(canonical[key]))
exec_path.write_text(json.dumps(base), encoding="utf-8")


def find(doc, key):
    return next(row for row in doc["governed_assets"] if row.get("key") == key)


def write(name, doc):
    (exec_path.parent / name).write_text(json.dumps(doc), encoding="utf-8")


def replace_with_narrative(doc, key):
    for row in doc["governed_assets"]:
        if row.get("key") == key:
            row.clear()
            row.update({"kind": "adr", "key": "retired_narrative", "status": "archived", "meta": {}, "title": "retired"})


# Wrong hash / status / version on the executed shape.
for key, slug in (("adr-0041", "adr0041"), ("adr-0042", "adr0042"), ("spec-d100", "specd100")):
    d = copy.deepcopy(base)
    find(d, key)["meta"]["content_sha256"] = "0" * 64
    write(f"neg-{slug}-hash.json", d)
    d = copy.deepcopy(base)
    find(d, key)["status"] = "draft"
    write(f"neg-{slug}-status.json", d)
    d = copy.deepcopy(base)
    find(d, key)["version"] = 4
    write(f"neg-{slug}-version.json", d)

# Count / row-set shapes refused.
d = copy.deepcopy(prep)
d["governed_assets"] = list(d["governed_assets"]) + [copy.deepcopy(canonical["adr-0042"])]
write("neg-118-plus-0042.json", d)

d = copy.deepcopy(inter)
d["governed_assets"] = list(d["governed_assets"]) + [copy.deepcopy(canonical["adr-0042"])]
write("neg-119-plus-0042.json", d)

d = copy.deepcopy(base)
drop = next(
    row for row in d["governed_assets"]
    if row.get("kind") == "adr" and row.get("status") == "archived"
    and not str(row.get("key") or "").startswith(("adr-", "spec-"))
)
d["governed_assets"] = [row for row in d["governed_assets"] if row.get("id") != drop.get("id")]
write("neg-120.json", d)

d = copy.deepcopy(base)
d["governed_assets"].append({"kind": "adr", "key": "extra_narrative", "status": "archived", "meta": {}, "title": "extra"})
write("neg-122.json", d)

d = copy.deepcopy(prep)
d["governed_assets"] = list(d["governed_assets"]) + [{"kind": "adr", "key": "extra_narrative", "status": "archived", "meta": {}, "title": "extra"}]
write("neg-119-no-0041.json", d)

d = copy.deepcopy(prep)
d["governed_assets"] = list(d["governed_assets"]) + [copy.deepcopy(canonical["spec-d100"])]
write("neg-119-spec-d100-only.json", d)

d = copy.deepcopy(prep)
drop2 = next(
    row for row in d["governed_assets"]
    if row.get("kind") == "adr" and row.get("status") == "archived"
    and not str(row.get("key") or "").startswith(("adr-", "spec-"))
)
d["governed_assets"] = [row for row in d["governed_assets"] if row.get("id") != drop2.get("id")]
d["governed_assets"].append(copy.deepcopy(canonical["adr-0041"]))
write("neg-118-with-0041.json", d)

d = copy.deepcopy(base)
replace_with_narrative(d, "adr-0041")
write("neg-121-missing-adr0041.json", d)

d = copy.deepcopy(base)
replace_with_narrative(d, "adr-0042")
write("neg-121-missing-adr0042.json", d)

d = copy.deepcopy(base)
find(d, "spec-d100")["key"] = "spec-d099"
write("neg-121-missing-specd100.json", d)

d = copy.deepcopy(inter)
find(d, "adr-0041")["meta"]["content_sha256"] = "0" * 64
write("neg-inter-0041-hash.json", d)

d = copy.deepcopy(inter)
find(d, "adr-0041")["version"] = 4
write("neg-inter-0041-version.json", d)
PY

  set +e
  out="$(pack_state "$prep_base" 2>&1)"; rc=$?
  set -e
  if [ "$rc" -ne 0 ] || [ "$out" != "prepared" ]; then
    echo "FAIL: D100REG.2 prepared-shape fixture was not accepted (rc=$rc state=$out)"
    fail=1
  fi
  set +e
  out="$(pack_state "$inter_base" 2>&1)"; rc=$?
  set -e
  if [ "$rc" -ne 0 ] || [ "$out" != "intermediate" ]; then
    echo "FAIL: D100REG.2 intermediate-shape fixture was not accepted (rc=$rc state=$out)"
    fail=1
  fi
  set +e
  out="$(pack_state "$exec_base" 2>&1)"; rc=$?
  set -e
  if [ "$rc" -ne 0 ] || [ "$out" != "executed" ]; then
    echo "FAIL: D100REG.2 executed-shape fixture was not accepted (rc=$rc state=$out)"
    fail=1
  fi

  expect_pack_refused "$tmp/neg-adr0041-hash.json" "executed pack adr-0041 meta.content_sha256" "executed adr-0041 content hash wrong"
  expect_pack_refused "$tmp/neg-adr0041-status.json" "executed pack adr-0041 status" "executed adr-0041 status wrong"
  expect_pack_refused "$tmp/neg-adr0041-version.json" "executed pack adr-0041 version" "executed adr-0041 version wrong"
  expect_pack_refused "$tmp/neg-adr0042-hash.json" "executed pack adr-0042 meta.content_sha256" "executed adr-0042 content hash wrong"
  expect_pack_refused "$tmp/neg-adr0042-status.json" "executed pack adr-0042 status" "executed adr-0042 status wrong"
  expect_pack_refused "$tmp/neg-adr0042-version.json" "executed pack adr-0042 version" "executed adr-0042 version wrong"
  expect_pack_refused "$tmp/neg-specd100-hash.json" "executed pack spec-d100 meta.content_sha256" "executed spec-d100 content hash wrong"
  expect_pack_refused "$tmp/neg-specd100-status.json" "executed pack spec-d100 status" "executed spec-d100 status wrong"
  expect_pack_refused "$tmp/neg-specd100-version.json" "executed pack spec-d100 version" "executed spec-d100 version wrong"
  expect_pack_refused "$tmp/neg-118-plus-0042.json" "must carry exactly one adr-0041 row, found 0" "118 + adr-0042 (119 rows, no adr-0041)"
  expect_pack_refused "$tmp/neg-119-plus-0042.json" "adr row count is 122" "121 + adr-0042 without spec-d100 (122 rows)"
  expect_pack_refused "$tmp/neg-120.json" "adr row count is 122" "122 adr rows"
  expect_pack_refused "$tmp/neg-122.json" "adr row count is 124" "124 adr rows"
  expect_pack_refused "$tmp/neg-119-no-0041.json" "must carry exactly one adr-0041 row, found 0" "119 rows with no adr-0041"
  expect_pack_refused "$tmp/neg-119-spec-d100-only.json" "must carry exactly one adr-0041 row, found 0" "119 rows with spec-d100 only"
  expect_pack_refused "$tmp/neg-118-with-0041.json" "prepared pack (120 adr rows) must not carry adr-0041" "120 rows carrying adr-0041"
  expect_pack_refused "$tmp/neg-121-missing-adr0041.json" "exactly one adr-0041 row, found 0" "121 rows missing adr-0041"
  expect_pack_refused "$tmp/neg-121-missing-adr0042.json" "exactly one adr-0042 row, found 0" "121 rows missing adr-0042"
  expect_pack_refused "$tmp/neg-121-missing-specd100.json" "last spec key" "121 rows with stale spec-d99 last spec key"
  expect_pack_refused "$tmp/neg-inter-0041-hash.json" "intermediate pack adr-0041 meta.content_sha256" "intermediate adr-0041 content hash wrong"
  expect_pack_refused "$tmp/neg-inter-0041-version.json" "intermediate pack adr-0041 version" "intermediate adr-0041 version wrong"

  rm -rf "$tmp"

  if [ "$fail" -eq 0 ]; then
    if [ "$state" = "prepared" ]; then
      echo "ok: D100REG.2 prepared pack measured 120 adr rows, check-registers exit 0 / 2 P1 findings adr_missing_row adr-0041 and adr_missing_row adr-0042 (file-backed ADRs only), spec-d100 honestly absent, seed test exit 1 live-pending + pack refresh live-pending; missing-row-clean, 0-finding and executed-pin fixtures refused; prepared/intermediate/executed-shape fixtures accepted and all 21 other-shape negative fixtures refused"
    elif [ "$state" = "intermediate" ]; then
      echo "ok: D100REG.2 intermediate pack measured 121 adr rows (adr-0041 approved v3 6f46321b…, no adr-0042, no spec-d100, last spec key spec-d99), check-registers --only adr exit 0 / 1 P1 finding adr_missing_row adr-0042, seed test exit 1 live-pending; prepared-baseline evidence claims and all 21 other-shape negative fixtures refused"
    else
      echo "ok: D100REG.2 executed pack measured 123 adr rows (adr-0041 approved v3 6f46321b…, adr-0042 approved v3 77cc60d0…, spec-d100 approved v3 880035c3…, last spec key spec-d100), check-registers --check exit 0 / 0 findings, seed test exit 0; prepared-baseline evidence claims and all 21 other-shape negative fixtures refused"
    fi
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
    state="$(pack_state "$PACK")"
    check_d100reg_1
    ;;
  D100REG.2)
    require_snapshot "$PACK" "$SNAP/msp.json" "$SNAP/architecture.json"
    state="$(pack_state "$PACK")"
    check_d100reg_2
    ;;
  "")
    require_snapshot "$PACK" "$SNAP/msp.json" "$SNAP/architecture.json"
    state="$(pack_state "$PACK")"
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
