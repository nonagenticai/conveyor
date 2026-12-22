#!/usr/bin/env bash
# keybind_gap_governance-claims.sh — gap unit #3416: bind the unbound closed-unit @verify keys
# for governance, claims, records, ledger and ADR registers (#2069 #2178 #2214 #2497 #2509
# #2549 #2554 #2722 #2983).
#
# Dedicated offline harness (strict owner ruling 2026-12-22: no legacy tags on existing
# successor tests). Every check exercises the closed issue's scenario against the committed
# script, record, code artefact or an existing offline harness, and runs the real production
# instruments offline where they exist: check-s18-kata-gate.py, verify-project.py,
# seed-adr-register.py, check-registers.py, check_exemptions.py, action-residuals.py,
# generate-write-bindings.py, verify-claims.py, build-coverage.py, check-claims-feed.py,
# claim_screens_inventory.py, closure-open-items.py, audit-programme-conformance.py and
# build-walk-coverage.py, plus their fixture suites and temp-dir fixtures. Deterministic and
# offline: no network, no gh, no database, no Rust compile, no Playwright.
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

# The write-binding map is derived from the test tree (#3382); one execution serves #2497
# (RUP-RECORD.3) and #2549 (CLM.R2), both of which own non-PROVEN action rows.
need_gwb=0
case "$only" in
  ""|KBR.GOVCLAIMS.2497|KBR.GOVCLAIMS.2549) need_gwb=1 ;;
esac
gwb_rc=0
if [ "$need_gwb" -eq 1 ]; then
  if ! python3 -I scripts/claims/generate-write-bindings.py --check >"$WORK/gwb.log" 2>&1; then
    gwb_rc=1
  fi
fi

# ── #2069 S18: GOVERNANCE-S18 chunk ────────────────────────────────────────────────────────
if runs KBR.GOVCLAIMS.2069; then
  part_ok=1

  # Executed production instruments for the S18 acceptance, offline:
  #   scripts/check-s18-kata-gate.py is the real clause-bound gate instrument (--self-test
  #     proves every manifest gate clause maps to existing annotated tests in the tree;
  #     --binding prints the machine-readable binding map);
  #   scripts/verify-project.py is the real project verifier (--self-test proves its rules on
  #     fixtures; --project S18 --kind snapshot runs the 14 snapshot-registry checks against
  #     docs/design/data and writes its evidence to a temp dir, never the committed receipt);
  #   scripts/ci/claim_truth.py is the production closure-review/receipt rule parser;
  #   scripts/ci/tests/test_audit_s18.py is the repository's S18 acceptance/audit suite.
  s18_gate_rc=0
  python3 -I scripts/check-s18-kata-gate.py --self-test >"$WORK/s18-gate.log" 2>&1 || s18_gate_rc=1
  python3 -I scripts/check-s18-kata-gate.py --binding >"$WORK/s18-binding.json" 2>"$WORK/s18-binding.err" || s18_gate_rc=1

  s18_vp_self_rc=0
  python3 -I scripts/verify-project.py --self-test >"$WORK/s18-vp-self.log" 2>&1 || s18_vp_self_rc=1

  s18_audit_rc=0
  python3 -I scripts/ci/tests/test_audit_s18.py >"$WORK/s18-audit.log" 2>&1 || s18_audit_rc=1

  s18_snapshot_rc=1
  mkdir -p "$WORK/s18-snapshot"
  if python3 scripts/verify-project.py --project S18 --kind snapshot --snapshot docs/design/data \
      --evidence-dir "$WORK/s18-snapshot" >"$WORK/s18-snapshot.log" 2>&1; then
    [ -f "$WORK/s18-snapshot/S18.json" ] && s18_snapshot_rc=0
  else
    # The manifest carries two command checks (S18-charter, S18-kata-gate) that a snapshot-kind
    # run does not execute, so the gate row fails; the receipt is still written only when the
    # verifier ran. The snapshot check rows are asserted in RUP-GOV.4.
    [ -f "$WORK/s18-snapshot/S18.json" ] && s18_snapshot_rc=0
  fi

  # The screen capture is a real PNG artifact: verify signature, chunk CRCs, IHDR, zlib stream
  # and decoded scanline length (no external image tool).
  s18_png_rc=0
  python3 -I - "$ROOT/docs/evidence/2026-12-12-s18-improvement-screen.png" >"$WORK/s18-png.log" 2>&1 <<'PY' || s18_png_rc=1
import pathlib
import struct
import sys
import zlib

data = pathlib.Path(sys.argv[1]).read_bytes()
if data[:8] != b"\x89PNG\r\n\x1a\n":
    raise SystemExit("the screen capture is not a PNG (bad signature)")
pos = 8
idat = b""
ihdr = None
chunks = 0
while pos < len(data):
    if pos + 12 > len(data):
        raise SystemExit("the PNG ends inside a chunk header")
    length = struct.unpack(">I", data[pos:pos + 4])[0]
    ctype = data[pos + 4:pos + 8]
    body = data[pos + 8:pos + 8 + length]
    if pos + 12 + length > len(data):
        raise SystemExit(f"the {ctype!r} chunk overruns the file")
    crc = struct.unpack(">I", data[pos + 8 + length:pos + 12 + length])[0]
    if (zlib.crc32(ctype + body) & 0xFFFFFFFF) != crc:
        raise SystemExit(f"the {ctype!r} chunk CRC does not match")
    if ctype == b"IHDR":
        ihdr = struct.unpack(">IIBBBBB", body)
    elif ctype == b"IDAT":
        idat += body
    chunks += 1
    pos += 12 + length
if pos != len(data) or ihdr is None or not idat:
    raise SystemExit("the PNG has no complete IHDR/IDAT stream")
width, height, depth, colour, compression, filt, interlace = ihdr
if width < 800 or height < 800:
    raise SystemExit(f"the screen capture is too small: {width}x{height}")
if depth != 8 or colour != 2 or compression != 0 or filt != 0 or interlace != 0:
    raise SystemExit(f"unexpected PNG format: depth={depth} colour={colour} interlace={interlace}")
raw = zlib.decompress(idat)
expected = height * (1 + width * 3)
if len(raw) != expected:
    raise SystemExit(f"decoded scanline bytes {len(raw)} != {expected}")
print(f"PNG ok: {width}x{height}, {chunks} chunks, {len(raw)} decoded bytes")
PY

  if [ "$s18_gate_rc" -eq 0 ] && [ "$s18_png_rc" -eq 0 ]; then
    python3 -I - "$WORK/s18-binding.json" "$WORK/s18-gate.log" "$ROOT" >"$WORK/rup-gov-1.log" 2>&1 <<'PY'
import json
import pathlib
import re
import sys
import uuid

binding = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
gate_log = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
root = pathlib.Path(sys.argv[3])
if "2 clauses and 21 tests are mapped and bound" not in gate_log:
    raise SystemExit("check-s18-kata-gate.py --self-test did not bind the manifest clauses")
if binding.get("check_id") != "S18-kata-gate" or binding.get("project") != "S18":
    raise SystemExit("check-s18-kata-gate.py --binding is not the S18 gate binding")
filters = set(binding.get("filters") or [])
required = {
    "crates/actions/tests/benchmark_start.rs::a_declared_verdict_metric_needs_a_baseline_and_a_complete_suite",
    "crates/actions/tests/kata_benchmark.rs::an_all_cases_candidate_measures_the_all_cases_pairing",
    "apps/server/tests/benchmark_improvement.rs::an_all_cases_candidate_keeps_on_the_full_suite_pairing",
}
missing = sorted(required - filters)
if missing:
    raise SystemExit("the gate binding lacks the metric-declared-before-run tests: " + ", ".join(missing))
for ref in sorted(required):
    path, name = ref.split("::", 1)
    source = (root / path).read_text(encoding="utf-8")
    if not re.search(
        r"#\[\s*(?:tokio::)?test\b[^\]]*\]\s*(?:async\s+)?fn\s+" + re.escape(name) + r"\s*\(",
        source,
        re.S,
    ):
        raise SystemExit(f"the gate names {name} but {path} defines no such annotated test")

evidence = (root / "docs/evidence/2026-12-12-s18-all-cases-iteration.md").read_text(encoding="utf-8")
live = (root / "docs/evidence/2026-12-10-s18-katas-iteration.md").read_text(encoding="utf-8")
baseline_id = "01a267e2-5377-756e-bb33-c2582f2d60f2"
candidate_id = "01a2680f-0c03-701a-ba70-8e78a189051f"
for value in (baseline_id, candidate_id):
    uuid.UUID(value)
    if value not in evidence:
        raise SystemExit(f"the all-cases evidence does not name run {value}")
candidate = evidence.split("## The candidate", 1)
if len(candidate) != 2:
    raise SystemExit("the all-cases evidence has no candidate section")
candidate_section = candidate[1].split("## The comparison", 1)[0]
if "verdict_metric all_cases" not in candidate_section:
    raise SystemExit("the candidate run does not declare verdict_metric all_cases before it starts")
baseline_section = evidence.split("## The fresh baseline", 1)[1].split("## The candidate", 1)[0]
if baseline_id not in baseline_section or candidate_id not in candidate_section:
    raise SystemExit("the baseline/candidate sections do not pin their run ids")
if "## The deployed revision" not in evidence or "producer-path diff" not in evidence:
    raise SystemExit("the all-cases evidence does not record the deployed revision/producer-path check")
if "Revision:" not in live or "CONVEYOR_GIT_SHA" not in live:
    raise SystemExit("the live iteration evidence does not record the deployed revision")
print(
    "check-s18-kata-gate.py --self-test/--binding passed; the candidate declares verdict_metric "
    "all_cases and both runs record one deployed revision"
)
PY
    rup_gov_1=$?
  else
    rup_gov_1=1
  fi
  if [ "$rup_gov_1" -eq 0 ]; then
    ok "RUP-GOV.1" "check-s18-kata-gate --self-test/--binding binds the metric-before-run tests and the recorded candidate declares verdict_metric all_cases on one deployed revision"
  else
    bad "RUP-GOV.1" "the S18 gate instrument or the recorded all-cases metric/deployed revision check failed"
    part_ok=0
  fi

  rup_gov_2=0
  [ "$s18_gate_rc" -eq 0 ] || rup_gov_2=1
  python3 -I - "$WORK/s18-binding.json" "$ROOT" >"$WORK/rup-gov-2.log" 2>&1 <<'PY' || rup_gov_2=1
import json
import math
import pathlib
import re
import sys


def exact_mcnemar(a_only: int, b_only: int) -> float:
    n = a_only + b_only
    if n == 0:
        return 1.0
    tail = sum(math.comb(n, k) for k in range(0, min(a_only, b_only) + 1)) / (2 ** n)
    return min(1.0, 2.0 * tail)


root = pathlib.Path(sys.argv[2])
binding = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
filters = set(binding.get("filters") or [])
for ref in (
    "crates/actions/tests/kata_benchmark.rs::an_all_cases_candidate_measures_the_all_cases_pairing",
    "crates/actions/tests/kata_revert.rs::a_measured_regression_reverts_the_candidate",
    "crates/actions/tests/kata_revert.rs::a_flat_or_incomparable_result_adopts_nothing",
):
    if ref not in filters:
        raise SystemExit(f"the gate binding lacks the recorded-verdict test {ref}")

evidence = (root / "docs/evidence/2026-12-12-s18-all-cases-iteration.md").read_text(encoding="utf-8")
row = next((line for line in evidence.splitlines() if line.startswith("| all_cases |")), None)
if row is None:
    raise SystemExit("the all-cases comparison row is absent")
cells = [cell.strip().strip("*").strip() for cell in row.strip().strip("|").split("|")]
a_only, b_only, recorded_p = int(cells[3]), int(cells[4]), float(cells[6])
computed = exact_mcnemar(a_only, b_only)
if abs(computed - recorded_p) > 1e-12:
    raise SystemExit(f"recorded all_cases p {recorded_p} != exact McNemar {computed} for ({a_only}, {b_only})")
if computed < 0.05:
    raise SystemExit("the all-cases comparison was expected to be non-decisive (p >= 0.05)")
if "Recorded verdict on the candidate: **`inconclusive`**" not in evidence:
    raise SystemExit("the non-decisive comparison is not named inconclusive in the evidence")
if "**`keep`**" in evidence.split("## The comparison", 1)[1].split("## The pre-registered", 1)[0]:
    raise SystemExit("the non-decisive comparison was reported as success")

review = (root / "docs/evidence/standards-authoring/closure-review/S18.md").read_text(encoding="utf-8")
match = re.search(r"(\d+) baseline-only vs (\d+) candidate-only", review)
if match is None:
    raise SystemExit("the closure review does not record the later comparison's discordant counts")
review_b_only, review_a_only = int(match.group(1)), int(match.group(2))
computed_review = exact_mcnemar(review_a_only, review_b_only)
if round(computed_review, 4) != 0.0013:
    raise SystemExit(
        f"recorded 0.0013 != exact McNemar {computed_review} for ({review_a_only}, {review_b_only})"
    )
if "`all_cases p = 0.0013`" not in review or "verdict **`revert`**" not in review:
    raise SystemExit("the closure review does not record the decisive revert under all_cases")
if not (computed_review < 0.05 and review_a_only < review_b_only):
    raise SystemExit("the revert verdict disagrees with the exact McNemar direction")
print(
    "exact McNemar reproduces the recorded all_cases p = 0.1435 (inconclusive, named not success) "
    "and the later p = 0.0013 revert; the gate binds the all-cases/verdict tests"
)
PY
  if [ "$rup_gov_2" -eq 0 ]; then
    ok "RUP-GOV.2" "exact McNemar over the recorded all-cases counts reproduces p=0.1435 (named inconclusive, never reported as success) and the later p=0.0013 revert; check-s18-kata-gate binds the verdict tests"
  else
    bad "RUP-GOV.2" "the recorded comparison verdict or the gate binding is inconsistent"
    part_ok=0
  fi

  rup_gov_3=0
  [ "$s18_gate_rc" -eq 0 ] || rup_gov_3=1
  [ "$s18_png_rc" -eq 0 ] || rup_gov_3=1
  python3 -I - "$WORK/s18-binding.json" "$ROOT" >"$WORK/rup-gov-3.log" 2>&1 <<'PY' || rup_gov_3=1
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[2])
binding = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
filters = set(binding.get("filters") or [])
required = {
    "apps/web/src/screens/improvement.rs::the_all_cases_cell_names_the_metric_and_a_small_p_is_never_zero",
    "apps/web/e2e/improvement.spec.ts::the seeded suite shows its controls, baseline, verdicts and significance-gated regressions",
    "apps/web/e2e/improvement.spec.ts::the coverage suite shows an all-cases keep the graded view cannot see",
}
missing = sorted(required - filters)
if missing:
    raise SystemExit("the screen gate binding lacks tests: " + ", ".join(missing))

evidence = (root / "docs/evidence/2026-12-12-s18-all-cases-iteration.md").read_text(encoding="utf-8")
row = next((line for line in evidence.splitlines() if line.startswith("| all_cases |")), None)
if row is None:
    raise SystemExit("the all-cases comparison row is absent")
cells = [cell.strip().strip("*").strip() for cell in row.strip().strip("|").split("|")]
a_only, b_only, recorded_p = int(cells[3]), int(cells[4]), float(cells[6])
screen = evidence.split("## The screen (S18U2.4)", 1)
if len(screen) != 2:
    raise SystemExit("the evidence has no screen read-back section")
screen_section = screen[1]
for needle in (
    f"a-only {a_only}",
    f"b-only {b_only}",
    f"p {recorded_p:.3f}",
    "docs/evidence/2026-12-12-s18-improvement-screen.png",
):
    if needle not in screen_section:
        raise SystemExit(f"the screen read-back lacks {needle!r}")
if "never `0.000`" not in screen_section:
    raise SystemExit("the screen read-back does not record the non-zero p rendering rule")
print(
    "the gate binds the improvement-screen tests; the screen read-back names a-only 12, b-only 5, "
    "p 0.143 and the decoded PNG capture"
)
PY
  if [ "$rup_gov_3" -eq 0 ]; then
    ok "RUP-GOV.3" "the screen capture decodes as a complete PNG, the screen tests are bound, and the read-back matches the recorded API counts/verdict/p"
  else
    bad "RUP-GOV.3" "the screen capture, gate binding or screen read-back is inconsistent"
    part_ok=0
  fi

  # RUP-GOV.4: the live `verify-project.py --project S18` S18-charter clause needs the real
  # programme-record transport (CONVEYOR_SSH_KEY/CONVEYOR_HOST, network). Offline this runs the
  # real verifier's snapshot-kind pass over docs/design/data (14 snapshot checks) into a temp
  # evidence dir, the verifier self-test, the production claim_truth closure/receipt parsers on
  # the committed S18 review and receipt, the gate instrument and the S18 audit suite.
  rup_gov_4=0
  [ "$s18_gate_rc" -eq 0 ] || rup_gov_4=1
  [ "$s18_vp_self_rc" -eq 0 ] || rup_gov_4=1
  [ "$s18_audit_rc" -eq 0 ] || rup_gov_4=1
  [ "$s18_snapshot_rc" -eq 0 ] || rup_gov_4=1
  python3 -I - "$WORK/s18-snapshot/S18.json" "$ROOT" >"$WORK/rup-gov-4.log" 2>&1 <<'PY' || rup_gov_4=1
import datetime as dt
import importlib.util
import json
import pathlib
import sys

snapshot_receipt = pathlib.Path(sys.argv[1])
root = pathlib.Path(sys.argv[2])
if not snapshot_receipt.is_file():
    raise SystemExit("verify-project --kind snapshot wrote no temp S18 receipt")
document = json.loads(snapshot_receipt.read_text(encoding="utf-8"))
checks = [row for row in document.get("checks") or [] if isinstance(row, dict)]
snapshot_checks = [row for row in checks if row.get("kind") == "snapshot"]
if len(snapshot_checks) < 14:
    raise SystemExit(f"expected the 14 S18 snapshot checks, got {len(snapshot_checks)}")
failed = [row.get("id") for row in snapshot_checks if row.get("result") != "pass"]
if failed:
    raise SystemExit("S18 snapshot checks failed: " + ", ".join(map(str, failed)))
failures = document.get("failures") or []
unexpected = [failure for failure in failures if not str(failure).startswith("gate ")]
if unexpected:
    raise SystemExit("unexpected S18 snapshot failures: " + "; ".join(unexpected))
if not any(
    "S18-charter" in str(failure) and "S18-kata-gate" in str(failure) for failure in failures
):
    raise SystemExit("snapshot-kind receipt did not name the two unrun command gate checks")


def load(name, relative):
    spec = importlib.util.spec_from_file_location(name, root / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


vp = load("verify_project_gov4", "scripts/verify-project.py")
manifest = vp.load_manifest(root / "acceptance" / "programme" / "S18.toml")
gate_checks = manifest.get("project", {}).get("gate_checks")
if not isinstance(gate_checks, list) or "S18-kata-gate" not in gate_checks:
    raise SystemExit("S18 manifest gate_checks does not bind S18-kata-gate")

ct = load("claim_truth_gov4", "scripts/ci/claim_truth.py")
review_text = (root / "docs/evidence/standards-authoring/closure-review/S18.md").read_text(
    encoding="utf-8"
)
open_items = ct.closure_review_open_items(review_text)
if open_items:
    raise SystemExit(f"S18 closure review carries open items: {open_items}")
receipt = json.loads((root / "docs/evidence/rework/S18.json").read_text(encoding="utf-8"))
generated = ct.parse_time(receipt.get("generated_at"))
if generated is None:
    raise SystemExit("committed S18 receipt carries no valid generated_at")
problem = ct.receipt_problem(receipt, "S18", generated + dt.timedelta(days=1), 30)
if problem is not None:
    raise SystemExit(f"committed S18 receipt is not a valid proof: {problem}")
print(
    "verify-project --kind snapshot passed all 14 S18 snapshot checks; claim_truth parses the "
    "closure review as no open items and the committed receipt as a valid green proof"
)
PY
  if [ "$rup_gov_4" -eq 0 ]; then
    ok "RUP-GOV.4" "verify-project's snapshot checks pass on the S18 snapshot, claim_truth finds no closure open item and accepts the committed receipt, and the verifier/kata-gate/audit suites exit zero"
  else
    bad "RUP-GOV.4" "the S18 closure record, receipt or verifier snapshot check is not green"
    part_ok=0
  fi

  rup_gov_5=0
  [ "$s18_gate_rc" -eq 0 ] || rup_gov_5=1
  [ "$s18_png_rc" -eq 0 ] || rup_gov_5=1
  python3 -I - "$ROOT" >"$WORK/rup-gov-5.log" 2>&1 <<'PY' || rup_gov_5=1
import pathlib
import re
import sys
import uuid

root = pathlib.Path(sys.argv[1])
evidence_path = root / "docs/evidence/2026-12-12-s18-all-cases-iteration.md"
evidence = evidence_path.read_text(encoding="utf-8")
review = (root / "docs/evidence/standards-authoring/closure-review/S18.md").read_text(encoding="utf-8")
for token in set(re.findall(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", evidence)):
    uuid.UUID(token)
for run_id in (
    "01a264b9-c337-7cd0-b1c5-3df12558a6fc",
    "01a267e2-5377-756e-bb33-c2582f2d60f2",
    "01a2680f-0c03-701a-ba70-8e78a189051f",
    "01a27814-847d-7e9c-b55b-8307a57f6e8f",
):
    uuid.UUID(run_id)
if "01a2680f-0c03-701a-ba70-8e78a189051f" not in evidence:
    raise SystemExit("the dated evidence file does not name the candidate run id")
commands = evidence.split("## Commands", 1)
if len(commands) != 2:
    raise SystemExit("the dated evidence file has no Commands section")
for needle in ("benchmark_runs.compare", "kata.measure", "kata.close"):
    if needle not in commands[1]:
        raise SystemExit(f"the evidence Commands section lacks {needle}")
if "docs/evidence/2026-12-12-s18-improvement-screen.png" not in evidence:
    raise SystemExit("the evidence does not name the screen read-back capture")
if "2026-12-15" not in review or "## Evidence added 2026-12-15" not in review:
    raise SystemExit("the closure review does not link the 2026-12-15 evidence update")
if "01a27814-847d-7e9c-b55b-8307a57f6e8f" not in review or "benchmark_runs.compare" not in review:
    raise SystemExit("the closure review does not record the later comparison run/read-back")
print(
    "the dated S18 evidence parses (valid run UUIDs, Commands, comparison, screen capture link) "
    "and the closure review links the 2026-12-15 evidence"
)
PY
  if [ "$rup_gov_5" -eq 0 ]; then
    ok "RUP-GOV.5" "the dated S18 evidence names valid run ids, the comparison/commands, the screen read-back capture and the closure-review evidence link (gate and PNG checks executed)"
  else
    bad "RUP-GOV.5" "the dated S18 evidence file is incomplete or inconsistent"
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
  python3 -I scripts/seed-adr-register.py --self-test >>"$WORK/adrcheck.log" 2>&1 || adrsrc1=1
  python3 -I - "$WORK/adrcheck.log" "$ROOT" >"$WORK/adrcheck-parse.log" 2>&1 <<'PY' || adrsrc1=1
import importlib.util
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
self_test = re.search(r"self-test: (\d+) checks passed", out)
if self_test is None or int(self_test.group(1)) < 17:
    raise SystemExit("seed-adr-register --self-test did not pass its fixture checks")
# Run the production parser over the real tree: the five package rows are built from their
# source files and carry no register error.
spec = importlib.util.spec_from_file_location(
    "seed_adr_register_audit", root / "scripts" / "seed-adr-register.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
register = module.build_register(root)
if register.errors:
    raise SystemExit("seed-adr-register --check reported errors: " + "; ".join(register.errors))
keys = {row.key for row in register.rows}
missing = [f"adr-{n:04d}" for n in range(29, 34) if f"adr-{n:04d}" not in keys]
if missing:
    raise SystemExit("seed-adr-register did not build the package ADR rows: " + ", ".join(missing))
print(
    f"seed-adr-register --check/--self-test OK; {len(sources)} sources built by the production "
    "parser include ADR 0029..0033"
)
PY
  if [ "$adrsrc1" -eq 0 ]; then
    ok "ADRSRC.1" "seed-adr-register --check and its fixture self-test pass and the production parser builds ADR 0029..0033 from the tree sources"
  else
    bad "ADRSRC.1" "seed-adr-register --check/--self-test failed or lacks the five sources"
    part_ok=0
  fi

  adrsrc2=0
  python3 -I scripts/check-registers.py --snapshot docs/design/data --only adr >"$WORK/check-registers.json" 2>"$WORK/check-registers.err" || adrsrc2=1
  python3 -I scripts/check-registers.py --self-test >"$WORK/adrsrc2.log" 2>&1 || adrsrc2=1
  python3 -I - "$WORK/check-registers.json" "$ROOT" >>"$WORK/adrsrc2.log" 2>&1 <<'PY' || adrsrc2=1
import importlib.util
import json
import pathlib
import sys
import tempfile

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
all_rows = artefacts.get("governed_assets", [])
rows = {str(row.get("key")) for row in all_rows if row.get("kind") == "adr"}
missing = sorted(five - rows)
if missing:
    raise SystemExit("snapshot lacks governed adr rows: " + ", ".join(missing))
# Real fixture: remove adr-0033 from a temp snapshot and prove the production checker reports
# adr_missing_row for it (the `--self-test` also exercises its own fixture matrix).
kept = [
    row
    for row in all_rows
    if not (row.get("kind") == "adr" and row.get("key") == "adr-0033")
]
if len(kept) != len(all_rows) - 1:
    raise SystemExit("the snapshot carries no adr-0033 row to remove in the fixture")
spec = importlib.util.spec_from_file_location(
    "check_registers_audit", root / "scripts" / "check-registers.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
with tempfile.TemporaryDirectory() as tmp:
    snap = pathlib.Path(tmp)
    (snap / "artefacts.json").write_text(
        json.dumps({"governed_assets": kept}), encoding="utf-8"
    )
    (snap / "msp.json").write_text("{}", encoding="utf-8")
    (snap / "architecture.json").write_text("{}", encoding="utf-8")
    negative = module.run_checks(snap, root, only={"adr"})
hits = [
    finding
    for finding in negative.get("findings", [])
    if finding.get("check") == "adr_missing_row" and finding.get("subject") == "adr-0033"
]
if not hits:
    raise SystemExit("the check-registers fixture did not report the removed adr-0033 row")
print(
    "check-registers --self-test and the temp-snapshot fixture pass; the committed snapshot "
    "reports no missing/orphan/content-mismatch for adr-0029..adr-0033"
)
PY
  if [ "$adrsrc2" -eq 0 ]; then
    ok "ADRSRC.2" "check-registers --self-test and the temp-fixture negative run pass, and the committed snapshot has no finding for adr-0029..adr-0033"
  else
    bad "ADRSRC.2" "check-registers reports a finding for the five package ADR sources or the fixture failed"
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
  # The fixture must stay date-safe: run the production self-test on explicit later/past clocks
  # too, so a hardcoded review date would red here regardless of today's date.
  python3 -I scripts/ci/check_exemptions.py --self-test --today 2031-06-01 >"$WORK/exempt-future.log" 2>&1 || exempt=1
  python3 -I scripts/ci/check_exemptions.py --self-test --today 2026-12-11 >"$WORK/exempt-past.log" 2>&1 || exempt=1
  python3 -I - "$WORK/exempt.log" "$WORK/exempt-future.log" "$WORK/exempt-past.log" >"$WORK/exempt-parse.log" 2>&1 <<'PY' || exempt=1
import pathlib
import sys

for path_text in sys.argv[1:]:
    out = pathlib.Path(path_text).read_text(encoding="utf-8")
    if "check-exemptions: self-test OK" not in out:
        raise SystemExit(f"{path_text}: check-exemptions --self-test did not report OK")
    passed = sum(1 for line in out.splitlines() if line.startswith("PASS "))
    failed = sum(1 for line in out.splitlines() if line.startswith("FAIL"))
    if passed != 6 or failed != 0:
        raise SystemExit(
            f"{path_text}: expected 6 passed / 0 failed, got {passed} passed / {failed} failed"
        )
PY
  bash scripts/ci/tests/exemption_discipline.sh >>"$WORK/exempt.log" 2>&1 || exempt=1
  if [ "$exempt" -eq 0 ]; then
    ok "EXEMPTDATE.1" "check_exemptions.py --self-test passes 6/0 on today's date and explicit later/past clocks (2031-06-01, 2026-12-11) and exemption_discipline.sh exits zero"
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

  rec1=0
  python3 -I scripts/ci/tests/test_verify_claims.py ProjectAcceptance >"$WORK/rup-record-1.log" 2>&1 || rec1=1
  python3 -I scripts/ci/tests/test_claim_truth.py >>"$WORK/rup-record-1.log" 2>&1 || rec1=1
  python3 -I - "$ROOT" >>"$WORK/rup-record-1.log" 2>&1 <<'PY' || rec1=1
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])


def load(name: str, relative: str):
    spec = importlib.util.spec_from_file_location(name, root / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


vp = load("verify_project_rec1", "scripts/verify-project.py")
ct = load("claim_truth_rec1", "scripts/ci/claim_truth.py")
keys = sorted(path.stem for path in (root / "acceptance" / "programme").glob("*.toml"))
if len(keys) < 56:
    raise SystemExit(f"only {len(keys)} acceptance manifests found")
problems = []
honest = []
for key in keys:
    manifest = vp.load_manifest(root / "acceptance" / "programme" / f"{key}.toml")
    project = manifest.get("project")
    if not isinstance(project, dict):
        problems.append(f"{key}: manifest carries no [project]")
        continue
    declared = {str(check.get("id")) for check in manifest.get("check", []) if isinstance(check, dict)}
    for check_id in project.get("gate_checks") or []:
        if str(check_id) not in declared:
            problems.append(f"{key}: gate check {check_id} resolves to no manifest check")
    receipt_path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    if not receipt_path.is_file():
        honest.append(key)
        continue
    try:
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        problems.append(f"{key}: unreadable receipt ({exc})")
        continue
    verdict = receipt.get("verdict")
    if verdict not in {"green", "red"}:
        problems.append(f"{key}: invalid receipt verdict {verdict!r}")
    elif verdict == "green" and receipt.get("failures"):
        problems.append(f"{key}: green receipt carries failures")
    if receipt.get("generated_at") is not None and ct.parse_time(receipt.get("generated_at")) is None:
        problems.append(f"{key}: receipt generated_at is not a valid timestamp")
if len(honest) > 50:
    problems.append(f"too many HONEST-EMPTY rows: {len(honest)}")
if problems:
    raise SystemExit("; ".join(problems))
print(
    f"{len(keys)} manifests parsed by verify-project.load_manifest and gate checks resolved; "
    f"{len(honest)} named HONEST-EMPTY; every receipt carries a valid verdict"
)
PY
  if [ "$rec1" -eq 0 ]; then
    ok "RUP-RECORD.1" "the ProjectAcceptance and claim_truth fixture suites pass and production load_manifest/gate checks find every manifest has a receipt verdict or is named HONEST-EMPTY"
  else
    bad "RUP-RECORD.1" "a project manifest or receipt is missing or invalid"
    part_ok=0
  fi

  rec2=0
  python3 scripts/build-coverage.py --self-test >>"$WORK/rup-record-2.log" 2>&1 || rec2=1
  python3 scripts/build-coverage.py --check >>"$WORK/rup-record-2.log" 2>&1 || rec2=1
  python3 -I scripts/ci/check-claims-feed.py >"$WORK/claims-feed.log" 2>&1 || rec2=1
  python3 -I scripts/ci/check-claims-feed.py --self-test >>"$WORK/rup-record-2.log" 2>&1 || rec2=1
  if ! grep -q "every non-PROVEN row names an OPEN unit" "$WORK/claims-feed.log" 2>/dev/null; then
    rec2=1
  fi
  python3 -I scripts/ci/tests/test_verify_claims.py ProjectProbe >>"$WORK/rup-record-2.log" 2>&1 || rec2=1
  python3 -I - "$ROOT" >>"$WORK/rup-record-2.log" 2>&1 <<'PY' || rec2=1
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("build_coverage_rec2", root / "scripts" / "build-coverage.py")
bc = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = bc
spec.loader.exec_module(bc)
rows, seed_by, has_live = bc.programme_projects(root)
if not has_live:
    raise SystemExit("no live programme snapshot")
active = [row for row in rows if row.get("status") == "active"]
if len(active) < 57:
    raise SystemExit(f"expected at least the recorded 57 active project rows, found {len(active)}")
problems = []
honest = []
for row in active:
    key = row.get("key")
    receipt_path = root / "docs" / "evidence" / "rework" / f"{key}.json"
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
print(
    f"build-coverage.programme_projects derived {len(rows)} rows ({len(active)} active); "
    f"{len(honest)} named HONEST-EMPTY; no project falsely proven"
)
PY
  if [ "$rec2" -eq 0 ]; then
    ok "RUP-RECORD.2" "build-coverage.programme_projects derives the rows and its --self-test/--check pass; check-claims-feed + ProjectProbe pass and the studio claims feed names the owning units"
  else
    bad "RUP-RECORD.2" "project rows/receipts, coverage or the claims feed are inconsistent"
    part_ok=0
  fi

  rec3=0
  bash scripts/ci/tests/record_rollup.sh RUP-RECORD.3 >"$WORK/rup-record-3.log" 2>&1 || rec3=1
  [ "$gwb_rc" -eq 0 ] || rec3=1
  if [ "$rec3" -eq 0 ]; then
    ok "RUP-RECORD.3" "the residual action claims resolve by proof or named owner; action-residuals self-test/check, the fixture suite and the reproduced write-binding map pass"
  else
    bad "RUP-RECORD.3" "record_rollup.sh RUP-RECORD.3 or generate-write-bindings.py --check failed"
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
  python3 -I scripts/claims/action-residuals.py --summary >>"$WORK/clmr2.log" 2>&1 || clmr2=1
  [ "$gwb_rc" -eq 0 ] || clmr2=1
  python3 -I scripts/verify-claims.py --summary --bindings scripts/claims/write-bindings.json \
    >"$WORK/write-summary.log" 2>&1 || clmr2=1
  if ! grep -q "unbound 0" "$WORK/write-summary.log" 2>/dev/null; then
    clmr2=1
  fi
  python3 -I - "$ROOT" >>"$WORK/clmr2.log" 2>&1 <<'PY' || clmr2=1
import importlib.util
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location(
    "action_residuals_audit", root / "scripts" / "claims" / "action-residuals.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
ledger = module.load_json(module.LEDGER)
bindings = module.load_json(module.BINDINGS)
actions = module.action_rows(ledger)
honest = [row for row in actions if module.is_honest_empty(row)]
if len(honest) != 2 or any(
    "not configured (503" not in str(row.get("reason", "")) for row in honest
):
    raise SystemExit("the two typed-503 HONEST-EMPTY action rows do not match")
for row in actions:
    verdict = row.get("verdict")
    remediation = str(row.get("remediation_issue") or "")
    if verdict in ("UNPROVEN", "MISSING") and remediation != module.REMEDIATION:
        raise SystemExit(f"{row.get('id')}: remediation is {remediation!r}, not {module.REMEDIATION!r}")
    if verdict == "HONEST-EMPTY" and not remediation.startswith("#"):
        raise SystemExit(f"{row.get('id')}: HONEST-EMPTY row names no owning unit")
    if verdict == "PROVEN" and remediation == module.REMEDIATION:
        raise SystemExit(f"{row.get('id')}: PROVEN row carries remediation {module.REMEDIATION}")
expected = module.expected_residuals(ledger, bindings)
print(
    f"production action-residuals module: {len(actions)} action rows, "
    f"{len(honest)} typed-503 HONEST-EMPTY, {len(expected)} residuals expected"
)
PY
  if [ "$clmr2" -eq 0 ]; then
    ok "CLM.R2" "the production action-residuals module and --check/--self-test/--summary pass, generate-write-bindings --check reproduces the map and verify-claims --summary reports unbound 0"
  else
    bad "CLM.R2" "the action residual check, write-binding map or ledger ownership is not exact and complete"
    part_ok=0
  fi

  clmr4=0
  python3 -I scripts/ci/tests/test_verify_claims.py Claims.test_a_signed_in_screen_is_observed >"$WORK/clmr4.log" 2>&1 || clmr4=1
  python3 -I scripts/ci/tests/claim_screens_inventory.py --controls >>"$WORK/clmr4.log" 2>&1 || clmr4=1
  python3 -I scripts/ci/tests/claim_screens_inventory.py --self-test >>"$WORK/clmr4.log" 2>&1 || clmr4=1
  python3 -I scripts/ci/tests/claim_screens_inventory.py --inventory >>"$WORK/clmr4.log" 2>&1 || clmr4=1
  if [ "$clmr4" -eq 0 ]; then
    ok "CLM.R4" "test_verify_claims.py's screen test and claim_screens_inventory --controls/--self-test/--inventory pass: every probed screen row cites the committed screens.json sha256"
  else
    bad "CLM.R4" "the screen evidence test or claim_screens_inventory failed"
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
  python3 scripts/build-coverage.py --self-test >>"$WORK/consist1.log" 2>&1 || consist=1
  [ "$closure_full_rc" -eq 0 ] || consist=1
  python3 scripts/verify-claims.py --check >>"$WORK/consist1.log" 2>&1 || consist=1
  python3 -I scripts/verify-claims.py --self-test >>"$WORK/consist1.log" 2>&1 || consist=1
  python3 -I scripts/ci/tests/claim_screens_inventory.py --controls >>"$WORK/consist1.log" 2>&1 || consist=1
  node docs/design/scripts/check-coverage.cjs --self-test >>"$WORK/consist1.log" 2>&1 || consist=1
  node docs/design/scripts/check-coverage.cjs >>"$WORK/consist1.log" 2>&1 || consist=1
  if [ "$consist" -eq 0 ]; then
    ok "CONSIST.1" "the committed screen rows carry sha256(screens.json), test_verify_claims.py and the verify-claims/build-coverage self-tests pass, closure_reviews and verify-claims --check exit zero, and the node check-coverage gate/self-test pass"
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
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location(
    "seed_adr_register_audit2", root / "scripts" / "seed-adr-register.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
register = module.build_register(root)
if register.errors:
    raise SystemExit("seed-adr-register reported errors: " + "; ".join(register.errors))
by_key = {row.key: row for row in register.rows}
wanted = [f"spec-d{n}" for n in range(80, 87)]
missing = [key for key in wanted if key not in by_key]
if missing:
    raise SystemExit("the production seeder lacks spec rows: " + ", ".join(missing))
not_approved = [key for key in wanted if by_key[key].status != "approved"]
if not_approved:
    raise SystemExit("the production seeder does not build approved rows: " + ", ".join(not_approved))
artefacts = json.loads((root / "docs/design/data/artefacts.json").read_text(encoding="utf-8"))
snapshot_rows = {
    str(row.get("key")): row
    for row in artefacts.get("governed_assets", [])
    if row.get("kind") == "adr"
}
missing = [key for key in wanted if key not in snapshot_rows]
if missing:
    raise SystemExit("the snapshot is missing spec rows: " + ", ".join(missing))
not_approved = [key for key in wanted if snapshot_rows[key].get("status") != "approved"]
if not_approved:
    raise SystemExit("snapshot spec rows not approved: " + ", ".join(not_approved))
print(
    "the production seeder builds spec-d80..spec-d86 approved (self-test covers the idempotent "
    "second apply) and the committed snapshot carries all seven approved"
)
PY
  if [ "$adrr1" -eq 0 ]; then
    ok "ADRR.1" "seed-adr-register --check and its idempotent-apply self-test pass, the production seeder builds spec-d80..spec-d86 approved and the snapshot carries them approved"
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
  python3 -I scripts/build-walk-coverage.py --self-test >>"$WORK/gov5.log" 2>&1 || gov5=1
  python3 -I scripts/build-walk-coverage.py --print >"$WORK/walk-coverage.json" 2>>"$WORK/gov5.log" || gov5=1
  python3 -I - "$WORK/walk-coverage.json" "$ROOT" >>"$WORK/gov5.log" 2>&1 <<'PY' || gov5=1
import importlib.util
import json
import pathlib
import sys

raw = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
start = raw.find("{")
if start < 0:
    raise SystemExit("build-walk-coverage --print emitted no JSON")
coverage = json.loads(raw[start:])
if coverage.get("gaps"):
    raise SystemExit("walk coverage reports gaps: " + "; ".join(map(str, coverage["gaps"][:3])))
route = next(
    (row for row in coverage.get("routes", []) if isinstance(row, dict) and row.get("walk") == "/governance"),
    None,
)
if route is None:
    raise SystemExit("the built walk coverage lacks /governance")
if route.get("room") != "governance" or route.get("view") != "GovernanceScreen":
    raise SystemExit(f"the /governance coverage row is {route.get('room')!r}/{route.get('view')!r}")
if not route.get("registered"):
    raise SystemExit("the /governance route is not registered in the walk coverage")
root = pathlib.Path(sys.argv[2])
spec = importlib.util.spec_from_file_location(
    "build_walk_coverage_audit", root / "scripts" / "build-walk-coverage.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
spec.loader.exec_module(module)
entry = module.ROUTES.get("/governance")
if not entry or entry[0] != "governance":
    raise SystemExit("build-walk-coverage.py ROUTES lacks /governance in the governance room")
census = module.load_census()
row = next(
    (r for r in census.get("routes", []) if isinstance(r, dict) and r.get("pattern") == "/governance"),
    None,
)
if not row or row.get("room") != "governance" or row.get("view") != "GovernanceScreen":
    raise SystemExit("walk census lacks the /governance route in the governance room")
game_gaps = module.check_game(census)
if game_gaps:
    raise SystemExit("check_game reports gaps: " + "; ".join(game_gaps[:3]))
destinations = json.loads(
    (root / "crates/walk-game/data/destinations.json").read_text(encoding="utf-8")
)
if not any(
    isinstance(item, dict) and item.get("path") == "/governance"
    for item in (destinations.get("routes") or [])
):
    raise SystemExit("walk game destinations lack /governance")
print(
    "build-walk-coverage --check --game/--self-test/--print pass with gaps 0; ROUTES, census, "
    "game registry and destinations all carry /governance in the governance room"
)
PY
  if [ "$gov5" -eq 0 ]; then
    ok "GOV.5" "build-walk-coverage --check --game/--self-test/--print report gaps 0 and the production ROUTES/census/check_game/destinations carry /governance in the governance room"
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
