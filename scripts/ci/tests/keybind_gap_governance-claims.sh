#!/usr/bin/env bash
# keybind_gap_governance-claims.sh — gap unit #3416: bind the unbound closed-unit @verify keys
# for governance, claims, records, ledger and ADR registers (#2069 #2178 #2214 #2497 #2509
# #2549 #2554 #2722 #2983).
#
# Dedicated offline harness (strict owner ruling 2026-12-22: no legacy tags on existing
# successor tests). Every check exercises the closed issue's scenario against the committed
# script, record, code artefact or an existing offline harness. Deterministic and offline: no
# network, no gh, no database, no Rust compile, no Playwright.
#
# Usage: bash scripts/ci/tests/keybind_gap_governance-claims.sh [KBR.GOVCLAIMS.<issue>]
#        (no argument checks every part)
#
# @verify=KBR.GOVCLAIMS.2069
# @verify=KBR.GOVCLAIMS.2178
# @verify=KBR.GOVCLAIMS.2214
# @verify=KBR.GOVCLAIMS.2497
# @verify=KBR.GOVCLAIMS.2509
# @verify=KBR.GOVCLAIMS.2549
# @verify=KBR.GOVCLAIMS.2554
# @verify=KBR.GOVCLAIMS.2722
# @verify=KBR.GOVCLAIMS.2983
# @verify=RUP-GOV.1
# @verify=RUP-GOV.2
# @verify=RUP-GOV.3
# @verify=RUP-GOV.4
# @verify=RUP-GOV.5
# @verify=ADRSRC.1
# @verify=ADRSRC.2
# @verify=EXEMPTDATE.1
# @verify=RUP-RECORD.1
# @verify=RUP-RECORD.2
# @verify=RUP-RECORD.3
# @verify=RUP-RECORD.4
# @verify=RUP-RECORD.5
# @verify=RUP-RECORD.6
# @verify=RESEED.1
# @verify=RESEED.2
# @verify=CLM.R2
# @verify=CLM.R4
# @verify=CONSIST.1
# @verify=ADRR.1
# @verify=ADRR.2
# @verify=GOV.5
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|KBR.GOVCLAIMS.2069|KBR.GOVCLAIMS.2178|KBR.GOVCLAIMS.2214|KBR.GOVCLAIMS.2497|KBR.GOVCLAIMS.2509|KBR.GOVCLAIMS.2549|KBR.GOVCLAIMS.2554|KBR.GOVCLAIMS.2722|KBR.GOVCLAIMS.2983) ;;
  *) echo "keybind_gap_governance-claims: unknown unit id: $only" >&2; exit 2 ;;
esac

WORK="$(mktemp -d "${TMPDIR:-/tmp}/keybind-govclaims.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

fails=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fails=$((fails + 1)); }
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }

# Shared long-running checks used by more than one part.
need_tvc_full=0
case "$only" in
  ""|KBR.GOVCLAIMS.2497|KBR.GOVCLAIMS.2554) need_tvc_full=1 ;;
esac
tvc_full_rc=0
if [ "$need_tvc_full" -eq 1 ]; then
  if ! python3 -I scripts/ci/tests/test_verify_claims.py >"$WORK/test_verify_claims.log" 2>&1; then
    tvc_full_rc=1
  fi
fi

need_closure_full=0
case "$only" in
  ""|KBR.GOVCLAIMS.2509|KBR.GOVCLAIMS.2554) need_closure_full=1 ;;
esac
closure_full_rc=0
if [ "$need_closure_full" -eq 1 ]; then
  if ! bash scripts/ci/tests/closure_reviews.sh >"$WORK/closure_reviews.log" 2>&1; then
    closure_full_rc=1
  fi
fi

# ── #2069 S18: GOVERNANCE-S18 chunk ────────────────────────────────────────────────────────
if runs KBR.GOVCLAIMS.2069; then
  part_ok=1

  if bash scripts/ci/tests/governance_rollup.sh RUP-GOV.1 >"$WORK/rup-gov-1.log" 2>&1; then
    ok "RUP-GOV.1" "the S18 evidence declares the all-cases metric before the run and records the deployed revision"
  else
    bad "RUP-GOV.1" "governance_rollup.sh RUP-GOV.1 failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/governance_rollup.sh RUP-GOV.2 >"$WORK/rup-gov-2.log" 2>&1; then
    ok "RUP-GOV.2" "the iteration comparison records a decisive (or honestly non-decisive) verdict under the declared metric"
  else
    bad "RUP-GOV.2" "governance_rollup.sh RUP-GOV.2 failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/governance_rollup.sh RUP-GOV.3 >"$WORK/rup-gov-3.log" 2>&1; then
    ok "RUP-GOV.3" "screen 14 is present and the closure review records its read-back agreeing with the API"
  else
    bad "RUP-GOV.3" "governance_rollup.sh RUP-GOV.3 failed"
    part_ok=0
  fi

  # RUP-GOV.4: the live `verify-project.py --project S18` S18-charter clause needs the real
  # programme-record transport (CONVEYOR_SSH_KEY/CONVEYOR_HOST, network). The offline proof is
  # the corrected closure record plus the committed S18 acceptance receipt (all 17 checks,
  # including S18-charter and S18-kata-gate, pass) and the offline S18-kata-gate self-test.
  rup_gov_4=0
  python3 -I - "$ROOT" >"$WORK/rup-gov-4.log" 2>&1 <<'PY' || rup_gov_4=1
import json
import pathlib
import re
import sys
import tomllib

root = pathlib.Path(sys.argv[1])
review = root / "docs/evidence/standards-authoring/closure-review/S18.md"
text = review.read_text(encoding="utf-8")
match = re.search(r"^## Open items[ \t]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
if match is None:
    raise SystemExit("S18 closure review has no '## Open items' section")
body = "\n".join(
    line.strip()
    for line in match.group(1).splitlines()
    if line.strip() and not line.strip().startswith("<!--")
)
if body.lower() not in ("none.", "none", "no open items.", "no open items"):
    raise SystemExit(f"S18 closure review carries an open item: {body!r}")
manifest = tomllib.loads((root / "acceptance/programme/S18.toml").read_text(encoding="utf-8"))
gate_checks = manifest["project"]["gate_checks"]
receipt = json.loads((root / "docs/evidence/rework/S18.json").read_text(encoding="utf-8"))
if receipt.get("project") != "S18":
    raise SystemExit(f"S18 receipt is for {receipt.get('project')!r}")
if receipt.get("verdict") != "green" or receipt.get("failures"):
    raise SystemExit(
        f"S18 receipt is not green: verdict={receipt.get('verdict')!r} failures={receipt.get('failures')!r}"
    )
results = {c.get("id"): c.get("result") for c in receipt.get("checks", [])}
missing = [check_id for check_id in gate_checks if results.get(check_id) != "pass"]
if missing or results.get("gate") != "pass":
    raise SystemExit(f"S18 receipt does not pass its manifest gate checks: {missing}")
print(f"S18 closure review has no open item; receipt green across {len(gate_checks)} gate checks")
PY
  python3 -I scripts/check-s18-kata-gate.py --self-test >>"$WORK/rup-gov-4.log" 2>&1 || rup_gov_4=1
  if [ "$rup_gov_4" -eq 0 ]; then
    ok "RUP-GOV.4" "the corrected S18 closure record has no open item and the committed S18 acceptance receipt is green on every manifest gate check (kata-gate self-test passes)"
  else
    bad "RUP-GOV.4" "the S18 closure record or acceptance receipt is not green"
    part_ok=0
  fi

  if bash scripts/ci/tests/governance_rollup.sh RUP-GOV.5 >"$WORK/rup-gov-5.log" 2>&1; then
    ok "RUP-GOV.5" "the dated S18 evidence file names the run ids, comparison, screen read-back and closure link"
  else
    bad "RUP-GOV.5" "governance_rollup.sh RUP-GOV.5 failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2069" "every listed key of #2069 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2069" "one or more keys of #2069 failed"
  fi
fi

# ── #2178 publish: the five package ADR sources on main ───────────────────────────────────
if runs KBR.GOVCLAIMS.2178; then
  part_ok=1

  adrsrc1=0
  python3 -I scripts/seed-adr-register.py --check >"$WORK/adrcheck.log" 2>&1 || adrsrc1=1
  python3 -I - "$WORK/adrcheck.log" "$ROOT" >"$WORK/adrcheck-parse.log" 2>&1 <<'PY' || adrsrc1=1
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
root = pathlib.Path(sys.argv[2])
if "check: OK" not in out:
    raise SystemExit("seed-adr-register --check did not report check: OK")
match = re.search(r"ADR sources: (\d+) \(([^)]*)\)", out)
if match is None or int(match.group(1)) < 33:
    raise SystemExit("seed-adr-register --check lacks the ADR source list (>= 33 expected)")
sources = set(match.group(2).split(", "))
missing = [n for n in ("0029", "0030", "0031", "0032", "0033") if n not in sources]
if missing:
    raise SystemExit("missing ADR sources: " + ", ".join(missing))
for number in ("0029", "0030", "0031", "0032", "0033"):
    if not list((root / "docs/decisions").glob(f"{number}-*.md")):
        raise SystemExit(f"docs/decisions lacks the {number} source file")
PY
  if [ "$adrsrc1" -eq 0 ]; then
    ok "ADRSRC.1" "seed-adr-register --check reports check: OK and names the ADR 0029-0033 sources on the tree"
  else
    bad "ADRSRC.1" "seed-adr-register --check failed or lacks the five sources"
    part_ok=0
  fi

  adrsrc2=0
  python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr >"$WORK/check-registers.json" 2>"$WORK/check-registers.err" || adrsrc2=1
  python3 -I - "$WORK/check-registers.json" "$ROOT" >>"$WORK/adrsrc2.log" 2>&1 <<'PY' || adrsrc2=1
import json
import pathlib
import sys

doc = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
root = pathlib.Path(sys.argv[2])
five = {f"adr-{n:04d}" for n in range(29, 34)}
problems = []
for finding in doc.get("findings") or []:
    check = finding.get("check")
    subject = str(finding.get("subject") or "")
    if check == "adr_orphan_row":
        problems.append(f"{check} {subject}")
    if check in {"adr_missing_row", "adr_content_mismatch"} and subject in five:
        problems.append(f"{check} {subject}")
if problems:
    raise SystemExit("register findings for the five package ADRs: " + "; ".join(problems))
artefacts = json.loads((root / "docs/design/data/artefacts.json").read_text(encoding="utf-8"))
rows = {
    str(row.get("key"))
    for row in artefacts.get("governed_assets", [])
    if row.get("kind") == "adr"
}
missing = sorted(five - rows)
if missing:
    raise SystemExit("snapshot lacks governed adr rows: " + ", ".join(missing))
PY
  if [ "$adrsrc2" -eq 0 ]; then
    ok "ADRSRC.2" "check-registers over the snapshot reports no adr_missing_row/orphan/content-mismatch for adr-0029..adr-0033"
  else
    bad "ADRSRC.2" "check-registers reports a finding for the five package ADR sources"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2178" "every listed key of #2178 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2178" "one or more keys of #2178 failed"
  fi
fi

# ── #2214 ci: the exemption self-test is date-safe ────────────────────────────────────────
if runs KBR.GOVCLAIMS.2214; then
  part_ok=1
  exempt=0
  bash scripts/ci/check-exemptions.sh --self-test >"$WORK/exempt.log" 2>&1 || exempt=1
  python3 -I - "$WORK/exempt.log" >"$WORK/exempt-parse.log" 2>&1 <<'PY' || exempt=1
import pathlib
import sys

out = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
if "check-exemptions: self-test OK" not in out:
    raise SystemExit("check-exemptions --self-test did not report OK")
passed = sum(1 for line in out.splitlines() if line.startswith("PASS "))
failed = sum(1 for line in out.splitlines() if line.startswith("FAIL"))
if passed != 6 or failed != 0:
    raise SystemExit(f"expected 6 passed / 0 failed, got {passed} passed / {failed} failed")
PY
  bash scripts/ci/tests/exemption_discipline.sh >>"$WORK/exempt.log" 2>&1 || exempt=1
  if [ "$exempt" -eq 0 ]; then
    ok "EXEMPTDATE.1" "check-exemptions --self-test passes 6/0 on today's date and exemption_discipline.sh exits zero"
  else
    bad "EXEMPTDATE.1" "the date-safe exemption self-test or its discipline harness failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2214" "every listed key of #2214 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2214" "one or more keys of #2214 failed"
  fi
fi

# ── #2497 record: RECORD-CLAIMS chunk ─────────────────────────────────────────────────────
if runs KBR.GOVCLAIMS.2497; then
  part_ok=1

  if bash scripts/ci/tests/record_rollup.sh RUP-RECORD.1 >"$WORK/rup-record-1.log" 2>&1; then
    ok "RUP-RECORD.1" "every project acceptance manifest has a receipt verdict or is named HONEST-EMPTY"
  else
    bad "RUP-RECORD.1" "record_rollup.sh RUP-RECORD.1 failed"
    part_ok=0
  fi

  rec2=0
  python3 -I - "$ROOT" >"$WORK/rup-record-2.log" 2>&1 <<'PY' || rec2=1
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
snapshot = json.loads((root / "docs/design/data/programme.json").read_text(encoding="utf-8"))
active = [row for row in snapshot.get("projects", []) if row.get("status") == "active"]
if len(active) < 57:
    raise SystemExit(f"expected at least the recorded 57 project rows, found {len(active)}")
problems = []
honest = []
for row in active:
    key = row.get("key")
    receipt_path = root / "docs/evidence/rework" / f"{key}.json"
    if not receipt_path.is_file():
        honest.append(key)
        continue
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    verdict = receipt.get("verdict")
    if verdict not in {"green", "red"}:
        problems.append(f"{key}: invalid receipt verdict {verdict!r}")
    elif verdict == "green" and receipt.get("failures"):
        problems.append(f"{key}: falsely marked proven with failures")
if len(honest) > 50:
    problems.append(f"too many HONEST-EMPTY rows: {len(honest)}")
if problems:
    raise SystemExit("; ".join(problems))
print(f"{len(active)} active project rows, {len(honest)} named HONEST-EMPTY, no project falsely proven")
PY
  python3 scripts/build-coverage.py --check >>"$WORK/rup-record-2.log" 2>&1 || rec2=1
  python3 -I scripts/ci/check-claims-feed.py >"$WORK/claims-feed.log" 2>&1 || rec2=1
  if ! grep -q "every non-PROVEN row names an OPEN unit" "$WORK/claims-feed.log" 2>/dev/null; then
    rec2=1
  fi
  if [ "$rec2" -eq 0 ]; then
    ok "RUP-RECORD.2" "re-derived project rows and receipts agree, coverage is current and the studio claims feed names the owning units; no project is falsely proven"
  else
    bad "RUP-RECORD.2" "project rows/receipts, coverage or the claims feed are inconsistent"
    part_ok=0
  fi

  if bash scripts/ci/tests/record_rollup.sh RUP-RECORD.3 >"$WORK/rup-record-3.log" 2>&1; then
    ok "RUP-RECORD.3" "the residual action claims resolve by proof or named owner; action-residuals self-test, check and fixture suite pass"
  else
    bad "RUP-RECORD.3" "record_rollup.sh RUP-RECORD.3 failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/record_rollup.sh RUP-RECORD.4 >"$WORK/rup-record-4.log" 2>&1; then
    ok "RUP-RECORD.4" "the governed re-authoring path re-authors outputs with the same body and decide/publish gates"
  else
    bad "RUP-RECORD.4" "record_rollup.sh RUP-RECORD.4 failed"
    part_ok=0
  fi

  if [ "$tvc_full_rc" -eq 0 ]; then
    ok "RUP-RECORD.5" "test_verify_claims.py passed: the claims ledger and shortcut register match the snapshot and no output lacks a claim row"
  else
    bad "RUP-RECORD.5" "test_verify_claims.py failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/record_rollup.sh RUP-RECORD.6 >"$WORK/rup-record-6.log" 2>&1; then
    ok "RUP-RECORD.6" "the claims feed and its fixtures pass after the rebase"
  else
    bad "RUP-RECORD.6" "record_rollup.sh RUP-RECORD.6 failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2497" "every listed key of #2497 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2497" "one or more keys of #2497 failed"
  fi
fi

# ── #2509 ledger: re-seed after the served pack carries the four closed reviews ───────────
if runs KBR.GOVCLAIMS.2509; then
  part_ok=1

  reseed1=0
  python3 -I - "$ROOT" >"$WORK/reseed1.log" 2>&1 <<'PY' || reseed1=1
import json
import pathlib
import subprocess
import sys
import tempfile

root = pathlib.Path(sys.argv[1])
script = [sys.executable, "-I", "scripts/closure-open-items.py"]
checked = subprocess.run(
    script + ["--check", "--seed", "docs/evidence/closure-open-items.json"],
    cwd=root,
    capture_output=True,
    text=True,
)
if checked.returncode != 0 or "0 unclassified" not in checked.stdout:
    raise SystemExit(
        f"committed ledger check failed: rc={checked.returncode} "
        f"{checked.stdout.strip()} {checked.stderr.strip()}"
    )
ledger = json.loads((root / "docs/evidence/closure-open-items.json").read_text(encoding="utf-8"))
titles = ("S05 Board", "S06 Control plane", "S19 Eval builder", "T18 The real V2 UI")
rows = [
    row
    for row in ledger.get("reviews", [])
    if any(title in str(row.get("title", "")) for title in titles)
]
leaking = [row.get("review") for row in rows if row.get("items")]
if leaking:
    raise SystemExit("the closed reviews still carry ledger items: " + ", ".join(map(str, leaking)))

with tempfile.TemporaryDirectory() as tmp:
    pack = pathlib.Path(tmp) / "pack"
    pack.mkdir()
    pages = (
        ("s05", "Closure Review — S05 Board"),
        ("s06", "Closure Review — S06 Control plane"),
        ("s19", "Closure Review — S19 Eval builder"),
        ("t18", "Closure Review — T18 The real V2 UI"),
    )
    for slug, title in pages:
        (pack / f"output-{slug}.html").write_text(
            '<!doctype html><html><body><main class="doc-body" '
            'data-provenance-kind="closure-review"><h1>'
            + title
            + '</h1><h2>Open items</h2><p>None.</p></main></body></html>',
            encoding="utf-8",
        )
    issues = pathlib.Path(tmp) / "issues.json"
    issues.write_text("[]\n", encoding="utf-8")
    out = pathlib.Path(tmp) / "ledger.json"
    seeded = subprocess.run(
        script
        + [
            "--seed-out",
            str(out),
            "--issues",
            str(issues),
            "--outputs",
            str(pack),
            "--registry",
            "docs/design/data/issues.json",
        ],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if seeded.returncode != 0 or "4 reviews, 0 items" not in seeded.stdout:
        raise SystemExit(
            f"temp seed-out failed: rc={seeded.returncode} "
            f"{seeded.stdout.strip()} {seeded.stderr.strip()}"
        )
    documented = json.loads(out.read_text(encoding="utf-8"))
    if any(row.get("items") for row in documented.get("reviews", [])):
        raise SystemExit("temp seed-out attributed items to a None. review")
    again = subprocess.run(
        script
        + [
            "--check",
            "--seed",
            str(out),
            "--outputs",
            str(pack),
            "--registry",
            "docs/design/data/issues.json",
        ],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if again.returncode != 0 or "4 seeded reviews, 0 items" not in again.stdout:
        raise SystemExit(
            f"temp --check failed: rc={again.returncode} "
            f"{again.stdout.strip()} {again.stderr.strip()}"
        )
print(
    "committed ledger check passes with no carried item for the four closed reviews; "
    "a temp seed-out/check with the four at None. yields 4 reviews / 0 items"
)
PY
  [ "$closure_full_rc" -eq 0 ] || reseed1=1
  if [ "$reseed1" -eq 0 ]; then
    ok "RESEED.1" "the re-seeded closure ledger carries no open item for S05 Board, S06 Control plane, S19 Eval builder or T18 The real V2 UI; seed-out and --check pass on the four at None. and closure_reviews.sh exits zero"
  else
    bad "RESEED.1" "the closure ledger still carries a row/item for a closed review or the seed/check failed"
    part_ok=0
  fi

  reseed2=0
  python3 -I scripts/closure-open-items.py --self-test >"$WORK/reseed2.log" 2>&1 || reseed2=1
  bash scripts/ci/tests/closure_reviews.sh --self-test >>"$WORK/reseed2.log" 2>&1 || reseed2=1
  if [ "$reseed2" -eq 0 ]; then
    ok "RESEED.2" "closure-open-items.py --self-test and closure_reviews.sh --self-test pass: a re-staged review reuses its committed carriers and a text-different item refuses"
  else
    bad "RESEED.2" "the carrier reuse/refusal self-tests failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2509" "every listed key of #2509 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2509" "one or more keys of #2509 failed"
  fi
fi

# ── #2549 claims: restore the 2,180-output claim set and refuse a silent prune ───────────
if runs KBR.GOVCLAIMS.2549; then
  part_ok=1

  clmr2=0
  python3 -I scripts/claims/action-residuals.py --check >"$WORK/clmr2.log" 2>&1 || clmr2=1
  if ! grep -q "exact and complete" "$WORK/clmr2.log" 2>/dev/null; then
    clmr2=1
  fi
  python3 -I scripts/claims/action-residuals.py --self-test >>"$WORK/clmr2.log" 2>&1 || clmr2=1
  python3 -I - "$ROOT" >>"$WORK/clmr2.log" 2>&1 <<'PY' || clmr2=1
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
ledger = json.loads((root / "docs/evidence/claims.json").read_text(encoding="utf-8"))
actions = [row for row in ledger.get("rows", []) if row.get("kind") == "action"]
honest = [row for row in actions if row.get("verdict") == "HONEST-EMPTY"]
if len(honest) != 2 or any("not configured (503" not in str(row.get("reason", "")) for row in honest):
    raise SystemExit("the two typed-503 HONEST-EMPTY action rows do not match")
for row in actions:
    verdict = row.get("verdict")
    remediation = str(row.get("remediation_issue") or "")
    if verdict in ("UNPROVEN", "MISSING") and remediation != "#2997":
        raise SystemExit(f"{row.get('id')}: remediation is {remediation!r}, not '#2997'")
    if verdict == "HONEST-EMPTY" and not remediation.startswith("#"):
        raise SystemExit(f"{row.get('id')}: HONEST-EMPTY row names no owning unit")
    if verdict == "PROVEN" and remediation == "#2997":
        raise SystemExit(f"{row.get('id')}: PROVEN row carries remediation #2997")
print(
    f"{len(actions)} action rows: "
    f"{sum(1 for row in actions if row.get('verdict') != 'PROVEN')} non-PROVEN rows owned; "
    "2 typed-503 HONEST-EMPTY"
)
PY
  if [ "$clmr2" -eq 0 ]; then
    ok "CLM.R2" "every non-PROVEN action row names its owning unit and action-residuals.py --check is exact and complete (self-test passes)"
  else
    bad "CLM.R2" "the action residual check or ledger ownership is not exact and complete"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/test_verify_claims.py Claims.test_a_signed_in_screen_is_observed >"$WORK/clmr4.log" 2>&1; then
    ok "CLM.R4" "every probed screen row cites the committed screens.json sha256 and the unvisited screen stays UNPROVEN with no evidence"
  else
    bad "CLM.R4" "test_verify_claims.py Claims.test_a_signed_in_screen_is_observed failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2549" "every listed key of #2549 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2549" "one or more keys of #2549 failed"
  fi
fi

# ── #2554 claims: screen rows and derived coverage consistent ─────────────────────────────
if runs KBR.GOVCLAIMS.2554; then
  part_ok=1
  consist=0
  python3 -I - "$ROOT" >"$WORK/consist1.log" 2>&1 <<'PY' || consist=1
import hashlib
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
screens = root / "docs/evidence/claim-screens/screens.json"
digest = hashlib.sha256(screens.read_bytes()).hexdigest()
evidence = json.loads(screens.read_text(encoding="utf-8"))
ledger = json.loads((root / "docs/evidence/claims.json").read_text(encoding="utf-8"))
rows = [row for row in ledger.get("rows", []) if row.get("kind") == "screen"]
probed = {f"screen:{screen['key']}" for screen in evidence.get("screens", [])}
missing = probed - {row["id"] for row in rows}
if missing:
    raise SystemExit("probed screens lack ledger rows: " + ", ".join(sorted(missing)))
for row in rows:
    if row["id"] in probed:
        if (row.get("evidence") or {}).get("sha256") != digest:
            raise SystemExit(f"{row['id']} cites a stale screens.json digest")
    else:
        if row.get("evidence") is not None or row.get("verdict") != "UNPROVEN" or not row.get("reason"):
            raise SystemExit(f"{row['id']} unprobed row is not UNPROVEN with a reason and no evidence")
print(f"{len(rows)} screen rows cite screens.json sha256 {digest[:12]}... or stay UNPROVEN")
PY
  [ "$tvc_full_rc" -eq 0 ] || consist=1
  python3 scripts/build-coverage.py --check >>"$WORK/consist1.log" 2>&1 || consist=1
  [ "$closure_full_rc" -eq 0 ] || consist=1
  python3 scripts/verify-claims.py --check >>"$WORK/consist1.log" 2>&1 || consist=1
  if [ "$consist" -eq 0 ]; then
    ok "CONSIST.1" "every probed screen row cites sha256(screens.json), unprobed rows stay UNPROVEN with a reason, test_verify_claims.py passes, coverage is current and verify-claims --check passes"
  else
    bad "CONSIST.1" "the screen rows, test_verify_claims.py, coverage or verify-claims --check is not consistent"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2554" "every listed key of #2554 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2554" "one or more keys of #2554 failed"
  fi
fi

# ── #2722 record: SPEC_V2 D80-D86 carry spec-dNN register rows ────────────────────────────
if runs KBR.GOVCLAIMS.2722; then
  part_ok=1

  adrr1=0
  python3 -I scripts/seed-adr-register.py --check >"$WORK/adrr1.log" 2>&1 || adrr1=1
  if ! grep -q "check: OK" "$WORK/adrr1.log" 2>/dev/null; then
    adrr1=1
  fi
  python3 -I scripts/seed-adr-register.py --self-test >>"$WORK/adrr1.log" 2>&1 || adrr1=1
  python3 -I - "$ROOT" >>"$WORK/adrr1.log" 2>&1 <<'PY' || adrr1=1
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
artefacts = json.loads((root / "docs/design/data/artefacts.json").read_text(encoding="utf-8"))
rows = {
    str(row.get("key")): row
    for row in artefacts.get("governed_assets", [])
    if row.get("kind") == "adr"
}
wanted = [f"spec-d{n}" for n in range(80, 87)]
missing = [key for key in wanted if key not in rows]
if missing:
    raise SystemExit("missing spec rows: " + ", ".join(missing))
not_approved = [key for key in wanted if rows[key].get("status") != "approved"]
if not_approved:
    raise SystemExit("spec rows not approved: " + ", ".join(not_approved))
print("spec-d80..spec-d86 exist as approved governed assets")
PY
  if [ "$adrr1" -eq 0 ]; then
    ok "ADRR.1" "seed-adr-register --check is OK (self-test passes) and spec-d80..spec-d86 exist as approved register rows"
  else
    bad "ADRR.1" "the register check failed or the seven spec rows are absent/unapproved"
    part_ok=0
  fi

  adrr2=0
  python3 scripts/audit-programme-conformance.py \
    --snapshot docs/design/data \
    --findings docs/evidence/v1-conformance-findings.json \
    --findings docs/evidence/standards-findings.json \
    --deep-review docs/evidence/record-w3/deep-review-findings.json \
    --deep-review docs/evidence/record-w4/deep-review-findings.json \
    --rework-out "$WORK/rework-adrr.json" >"$WORK/adrr2.log" 2>&1 || adrr2=1
  python3 -I - "$WORK/rework-adrr.json" >>"$WORK/adrr2.log" 2>&1 <<'PY' || adrr2=1
import json
import pathlib
import sys

doc = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
package = next(
    (p for p in doc.get("packages", []) if p.get("key") == "adr_rows_complete:programme"),
    None,
)
wanted = {f"spec-d{n}" for n in range(80, 87)}
subjects = set()
if package:
    for evidence in package.get("evidence", []):
        subjects.update(str(s) for s in evidence.get("subjects", []))
reported = sorted(subjects & wanted)
if reported:
    raise SystemExit("adr_rows_complete still reports D80-D86 gaps: " + ", ".join(reported))
spec_gaps = sorted(subject for subject in subjects if subject.startswith("spec-d"))
if spec_gaps:
    raise SystemExit("adr_rows_complete reports SPEC decision gaps: " + ", ".join(spec_gaps))
print("adr_rows_complete reports no gap for spec-d80..spec-d86")
PY
  if [ "$adrr2" -eq 0 ]; then
    ok "ADRR.2" "the conformance audit's adr_rows_complete rule reports no gap for spec-d80..spec-d86 and no SPEC decision gap"
  else
    bad "ADRR.2" "the conformance audit still reports an adr_rows_complete gap for a SPEC decision"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2722" "every listed key of #2722 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2722" "one or more keys of #2722 failed"
  fi
fi

# ── #2983 governance & compliance: /governance walk parity ────────────────────────────────
if runs KBR.GOVCLAIMS.2983; then
  part_ok=1
  gov5=0
  python3 scripts/build-walk-coverage.py --check --game >"$WORK/gov5.log" 2>&1 || gov5=1
  if ! grep -q "gaps 0" "$WORK/gov5.log" 2>/dev/null; then
    gov5=1
  fi
  python3 -I - "$ROOT" >>"$WORK/gov5.log" 2>&1 <<'PY' || gov5=1
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
census = json.loads((root / "docs/evidence/walk-census.json").read_text(encoding="utf-8"))
rows = {row.get("pattern"): row for row in census.get("routes", []) if isinstance(row, dict)}
governance = rows.get("/governance")
if not governance or governance.get("room") != "governance" or governance.get("view") != "GovernanceScreen":
    raise SystemExit("walk census lacks the /governance route in the governance room")
destinations = json.loads((root / "crates/walk-game/data/destinations.json").read_text(encoding="utf-8"))


def has_governance(value):
    if isinstance(value, dict):
        if value.get("path") == "/governance":
            return True
        return any(has_governance(item) for item in value.values())
    if isinstance(value, list):
        return any(has_governance(item) for item in value)
    return False


if not has_governance(destinations):
    raise SystemExit("walk game destinations lack /governance")
build = (root / "scripts/build-walk-coverage.py").read_text(encoding="utf-8")
if '"/governance": ("governance"' not in build:
    raise SystemExit("build-walk-coverage.py ROUTES lacks /governance")
print("walk census and game data carry /governance in the governance room; walk coverage reports gaps 0")
PY
  if [ "$gov5" -eq 0 ]; then
    ok "GOV.5" "build-walk-coverage.py --check --game exits zero with gaps 0 and /governance is in the walk census and game data"
  else
    bad "GOV.5" "walk coverage or the /governance walk registration is not green"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.GOVCLAIMS.2983" "every listed key of #2983 is tagged and its offline check passed"
  else
    bad "KBR.GOVCLAIMS.2983" "one or more keys of #2983 failed"
  fi
fi

if [ "$fails" -ne 0 ]; then
  exit 1
fi
exit 0
