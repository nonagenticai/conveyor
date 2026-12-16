#!/usr/bin/env bash
# web_sheet_a11y.sh — GEMBA-WALK-SPEC §8 sheet dialog semantics, skip link and target size.
#
# A11Y1.1 — the action sheet is a modal dialog: role=dialog, aria-modal=true, a labelled
#   title, focus capture (mount focus + Tab trap), Escape closes, focus returns to the opener.
# A11Y1.2 — the shell renders a visible-on-focus skip link to #main and primary controls
#   meet the 44 px target.
# (The scenario tags live on apps/web/e2e/sheet-a11y.spec.ts; this inventory harness avoids
# repeating the literal tag so the id stays bound to one changed test file.)
#
# Inventory mode (default) proves the implementation carries the semantics and each scenario is
# bound to its exercising Playwright spec (apps/web/e2e/sheet-a11y.spec.ts). The live execution
# of that spec is the required `web-gate` run of the full Playwright suite at the PR head
# (web.yml); no Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_sheet_a11y.sh            # both scenarios
#      bash scripts/ci/tests/web_sheet_a11y.sh A11Y1.1   # one scenario
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

SHEET=apps/web/src/sheet.rs
SHELL=apps/web/src/app.rs
CSS=apps/web/public/shell.css
SPEC=apps/web/e2e/sheet-a11y.spec.ts

check_need() { # id file needle description
  local id="$1" file="$2" needle="$3" what="$4"
  if [ ! -f "$file" ]; then
    echo "FAIL: $id ($what: $file is missing)"
    return 1
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    echo "FAIL: $id ($what: $file does not carry '$needle')"
    return 1
  fi
  return 0
}

check_spec() { # id title
  local id="$1" title="$2"
  if [ ! -f "$SPEC" ]; then
    echo "FAIL: $id (exercising Playwright spec is missing: $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "@verify=$id" "$SPEC"; then
    echo "FAIL: $id (no @verify=$id tag in $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "$title" "$SPEC"; then
    echo "FAIL: $id (no tagged Playwright test '$title' in $SPEC)"
    return 1
  fi
  return 0
}

scenario_a11y_1_1() {
  local ok=0
  check_need A11Y1.1 "$SHEET" 'role="dialog"' 'the sheet carries role=dialog' || ok=1
  check_need A11Y1.1 "$SHEET" 'aria-modal="true"' 'the sheet carries aria-modal=true' || ok=1
  check_need A11Y1.1 "$SHEET" 'aria-labelledby=' 'the sheet names a labelled title' || ok=1
  check_need A11Y1.1 "$SHEET" 'on:keydown=on_keydown' 'the sheet handles its keydown' || ok=1
  check_need A11Y1.1 "$SHEET" '"Escape"' 'Escape closes the sheet' || ok=1
  check_need A11Y1.1 "$SHEET" 'focus_into_sheet' 'opening moves focus inside the sheet' || ok=1
  check_need A11Y1.1 "$SHEET" 'on_cleanup' 'closing returns focus to the opener' || ok=1
  check_need A11Y1.1 "$SHEET" 'SHEET_FOCUSABLE' 'Tab is trapped inside the sheet' || ok=1
  check_spec A11Y1.1 'an action sheet is a modal dialog: focus enters, Escape closes, focus returns to the opener' || ok=1
  return "$ok"
}

scenario_a11y_1_2() {
  local ok=0
  check_need A11Y1.2 "$SHELL" 'class="skip-link" href="#main"' 'the shell renders the skip link' || ok=1
  check_need A11Y1.2 "$SHELL" 'id="main"' 'the main region is the skip link target' || ok=1
  check_need A11Y1.2 "$SHELL" 'tabindex="-1"' 'the main region is focusable as a skip target' || ok=1
  check_need A11Y1.2 "$CSS" '.skip-link:focus' 'the skip link is visible on focus' || ok=1
  check_need A11Y1.2 "$CSS" 'min-height: 44px' 'primary controls meet the 44 px target' || ok=1
  check_spec A11Y1.2 'the skip link is first, visible on focus and moves focus to the main region' || ok=1
  return "$ok"
}

fail=0
run() { # id function
  if "$2"; then
    echo "ok: $1"
  else
    fail=1
  fi
}

case "${1:-}" in
  "") run A11Y1.1 scenario_a11y_1_1; run A11Y1.2 scenario_a11y_1_2 ;;
  A11Y1.1) run A11Y1.1 scenario_a11y_1_1 ;;
  A11Y1.2) run A11Y1.2 scenario_a11y_1_2 ;;
  *)
    echo "usage: web_sheet_a11y.sh [A11Y1.1|A11Y1.2]" >&2
    exit 2
    ;;
esac
exit "$fail"
