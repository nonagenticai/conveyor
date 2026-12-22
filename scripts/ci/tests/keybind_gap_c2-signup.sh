#!/usr/bin/env bash
# keybind_gap_c2-signup.sh — gap unit #3417: bind the unbound closed-unit @verify keys for the
# C2 data governance and signup rollups (#2796 #2987).
#
# Dedicated offline harness (strict owner ruling 2026-12-22: no legacy tags on existing
# successor tests). Each check exercises the closed issue's scenario against the committed
# code artefact or an existing offline harness. Deterministic and offline: no network, no gh,
# no database, no Rust compile, no Playwright.
#
# Usage: bash scripts/ci/tests/keybind_gap_c2-signup.sh [KBR.C2SIGNUP.2796|KBR.C2SIGNUP.2987]
#        (no argument checks every part)
#
# @verify=KBR.C2SIGNUP.2796
# @verify=KBR.C2SIGNUP.2987
# @verify=RUP-C2.1
# @verify=RUP-C2.2
# @verify=RUP-C2.3
# @verify=RUP-C2.4
# @verify=RUP-C2.5
# @verify=RUP-C2.6
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2
export PYTHONDONTWRITEBYTECODE=1

only="${1:-}"
case "$only" in
  ""|KBR.C2SIGNUP.2796|KBR.C2SIGNUP.2987) ;;
  *) echo "keybind_gap_c2-signup: unknown unit id: $only" >&2; exit 2 ;;
esac

WORK="$(mktemp -d "${TMPDIR:-/tmp}/keybind-c2signup.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

fails=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fails=$((fails + 1)); }
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }

# ── #2796 web: C2-DATA chunk ──────────────────────────────────────────────────────────────
if runs KBR.C2SIGNUP.2796; then
  part_ok=1

  if python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.1 >"$WORK/rup-c2-1.log" 2>&1; then
    ok "RUP-C2.1" "governance rows, quality measures and the quality gate pass (executed governance/quality/architecture CLIs with fixtures)"
  else
    bad "RUP-C2.1" "the executed governance/quality checks failed"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.2 >"$WORK/rup-c2-2.log" 2>&1; then
    ok "RUP-C2.2" "quality rules measure at read time and breaches name a recorded incident (executed check-data-quality CLI on the fixture and a mutated temp fixture)"
  else
    bad "RUP-C2.2" "the executed quality read-time checks failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/c2_data_rollup.sh RUP-C2.3 >"$WORK/rup-c2-3.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.3 >>"$WORK/rup-c2-3.log" 2>&1; then
    ok "RUP-C2.3" "the lineage read model and provenance query trace evidence and name gaps (data_lineage.sh + executed registry/catalogue/artefact checks)"
  else
    bad "RUP-C2.3" "the lineage checks failed"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.4 >"$WORK/rup-c2-4.log" 2>&1; then
    ok "RUP-C2.4" "master entities, source-of-truth matrix and identity crosswalk hold one canonical key (executed check-master-data CLI with fixtures)"
  else
    bad "RUP-C2.4" "the executed master-data checks failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/c2_data_rollup.sh RUP-C2.5 >"$WORK/rup-c2-5.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.5 >>"$WORK/rup-c2-5.log" 2>&1; then
    ok "RUP-C2.5" "C2 is registered at tranche 15 with coherent seed, plan, inception and label gates"
  else
    bad "RUP-C2.5" "the C2 registration checks failed"
    part_ok=0
  fi

  if bash scripts/ci/tests/c2_data_rollup.sh RUP-C2.6 >"$WORK/rup-c2-6.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.6 >>"$WORK/rup-c2-6.log" 2>&1; then
    ok "RUP-C2.6" "the served data surface exposes data.* actions and the destination invokes them (data_app_surface.sh + executed registry/artefact/walk checks)"
  else
    bad "RUP-C2.6" "the served data surface checks failed"
    part_ok=0
  fi

  # RUP-C2.7: the named Playwright test `c2_destination_views_render_and_relate` was absent
  # from the existing successor spec. The dedicated new spec carries the literal tag and the
  # scenario; this offline check proves the spec and the screen carry the four views, the
  # populated/empty/error states and the C2 artefact relation (the browser run is the web e2e
  # job, which discovers every spec under apps/web/e2e).
  rup_c2_7=0
  python3 -I - "$ROOT" >"$WORK/rup-c2-7.log" 2>&1 <<'PY' || rup_c2_7=1
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
spec_path = root / "apps/web/e2e/keybind_gap_c2_data_governance.spec.ts"
screen_path = root / "apps/web/src/screens/data_governance.rs"
if not spec_path.is_file():
    raise SystemExit("missing new Playwright spec apps/web/e2e/keybind_gap_c2_data_governance.spec.ts")
spec = spec_path.read_text(encoding="utf-8")
screen = screen_path.read_text(encoding="utf-8")
if spec.count("@verify" + "=RUP-C2.7") != 1:
    raise SystemExit("the new spec must carry the @verify tag for RUP-C2.7 exactly once")
if not re.search(
    r'test\(\s*"\s*@verify' r'=RUP-C2\.7[^"]*c2_destination_views_render_and_relate', spec
):
    raise SystemExit(
        "the new spec lacks test c2_destination_views_render_and_relate carrying the @verify tag for RUP-C2.7"
    )
if 'page.goto("/data")' not in spec:
    raise SystemExit("the new spec never visits /data")
for testid in (
    "data-catalogue",
    "data-catalogue-tables",
    "data-governance-view",
    "data-governance-coverage",
    "data-lineage",
    "data-lineage-gaps",
    "data-master-data",
    "data-master-entities",
    "data-master-crosswalk",
    "data-artefacts",
):
    if testid not in spec:
        raise SystemExit(f"the new spec never asserts {testid}")
for state in ("populated", "empty", "error"):
    if state not in spec.lower():
        raise SystemExit(f"the new spec does not exercise the {state} state")
if "forced error by the RUP-C2.7 spec" not in spec:
    raise SystemExit("the new spec does not stub an error state")
for token in ("data-entities.json", "data-architecture.md", "bpmn-delivery.mmd", "#2781", "#2784"):
    if token not in spec:
        raise SystemExit(f"the new spec does not assert the artefact relation {token}")
if ".only(" in spec:
    raise SystemExit("the new spec contains a .only test")
for token in (
    "data-catalogue",
    "data-governance-view",
    "data-lineage",
    "data-master-data",
    "data-artefacts",
    "docs/design/architecture/data-entities.json",
    "docs/design/architecture/data-architecture.md",
):
    if token not in screen:
        raise SystemExit(f"the data governance screen lacks {token}")
print(
    "new spec c2_destination_views_render_and_relate carries the @verify tag for RUP-C2.7, covers the four "
    "views in populated/empty/error states and the C2 artefact relation"
)
PY
  bash scripts/ci/tests/web_no_fixture.sh apps/web/src/screens/data_governance.rs >>"$WORK/rup-c2-7.log" 2>&1 || rup_c2_7=1
  python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-C2.7 >>"$WORK/rup-c2-7.log" 2>&1 || rup_c2_7=1
  if [ "$rup_c2_7" -eq 0 ]; then
    ok "RUP-C2.7" "the new Playwright test c2_destination_views_render_and_relate carries the @verify tag for RUP-C2.7, covers catalogue/governance/lineage/master-data populated/empty/error states and records the C2 artefact relation"
  else
    bad "RUP-C2.7" "the C2 destination view/state/relation test or its screen assertions are missing"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.C2SIGNUP.2796" "every listed key of #2796 is tagged and its offline check passed"
  else
    bad "KBR.C2SIGNUP.2796" "one or more keys of #2796 failed"
  fi
fi

# ── #2987 signup: intake, Telegram decision, approval-driven provisioning ─────────────────
if runs KBR.C2SIGNUP.2987; then
  part_ok=1

  if python3 -I scripts/ci/tests/keybind_gap_signup_cases.py RUP-SIGNUP.1 >"$WORK/rup-signup-1.log" 2>&1 \
     && bash scripts/ci/tests/signup_rollup.sh RUP-SIGNUP.1 >>"$WORK/rup-signup-1.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-SIGNUP.1 >>"$WORK/rup-signup-1.log" 2>&1; then
    ok "RUP-SIGNUP.1" "an intake request is queued (repeat already_pending, unsigned/closed refused) and announced on Telegram with Approve/Reject buttons"
  else
    bad "RUP-SIGNUP.1" "the intake/Telegram announce scenario failed"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/keybind_gap_signup_cases.py RUP-SIGNUP.2 >"$WORK/rup-signup-2.log" 2>&1 \
     && bash scripts/ci/tests/signup_rollup.sh RUP-SIGNUP.2 >>"$WORK/rup-signup-2.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-SIGNUP.2 >>"$WORK/rup-signup-2.log" 2>&1; then
    ok "RUP-SIGNUP.2" "only the bound Telegram approver can decide: unbound users are refused with signup_approver_required and no decision is recorded"
  else
    bad "RUP-SIGNUP.2" "the Telegram approver binding scenario failed"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/keybind_gap_signup_cases.py RUP-SIGNUP.3 >"$WORK/rup-signup-3.log" 2>&1 \
     && bash scripts/ci/tests/signup_rollup.sh RUP-SIGNUP.3 >>"$WORK/rup-signup-3.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-SIGNUP.3 >>"$WORK/rup-signup-3.log" 2>&1; then
    ok "RUP-SIGNUP.3" "approval provisions the tenant, admin user and one-time sealed licence token, sends the password email once and a repeat is an idempotent no-op"
  else
    bad "RUP-SIGNUP.3" "the approval-driven provisioning scenario failed"
    part_ok=0
  fi

  if python3 -I scripts/ci/tests/keybind_gap_signup_cases.py RUP-SIGNUP.4 >"$WORK/rup-signup-4.log" 2>&1 \
     && bash scripts/ci/tests/signup_rollup.sh RUP-SIGNUP.4 >>"$WORK/rup-signup-4.log" 2>&1 \
     && python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py RUP-SIGNUP.4 >>"$WORK/rup-signup-4.log" 2>&1; then
    ok "RUP-SIGNUP.4" "reject records the decision with decided_at/decided_by and creates no tenant"
  else
    bad "RUP-SIGNUP.4" "the reject decision scenario failed"
    part_ok=0
  fi

  if [ "$part_ok" -eq 1 ]; then
    ok "KBR.C2SIGNUP.2987" "every listed key of #2987 is tagged and its offline check passed"
  else
    bad "KBR.C2SIGNUP.2987" "one or more keys of #2987 failed"
  fi
fi

if [ "$fails" -ne 0 ]; then
  exit 1
fi
exit 0
