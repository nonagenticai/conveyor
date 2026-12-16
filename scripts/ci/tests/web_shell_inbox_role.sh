#!/usr/bin/env bash
# web_shell_inbox_role.sh — the shell carries the notifications inbox and the role view preset
# (conveyor#2737, scenario SHELL1.1).
#
#   SHELL1.1 — the inbox renders notifications and the role preset never grants authority.
#   Given notifications for the principal and a configured role
#   When the operator opens the inbox and assumes a role preset
#   Then notifications.list rows render
#   And the preset changes only the view and the manifest still gates every control
#
# This harness is offline and non-compiling: it proves the shell wiring is present in
# apps/web/src/status.rs, app.rs and state.rs, and that the exercising Playwright scenario is
# present in apps/web/e2e/shell-inbox-role.spec.ts. The browser proof is that spec in the web
# workflow; scenario attestation runs this script at the head.
#
# Run: bash scripts/ci/tests/web_shell_inbox_role.sh SHELL1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|SHELL1.1) ;;
  *)
    echo "usage: web_shell_inbox_role.sh [SHELL1.1]" >&2
    exit 2
    ;;
esac

STATUS=apps/web/src/status.rs
STATE=apps/web/src/state.rs
APP=apps/web/src/app.rs
SPEC=apps/web/e2e/shell-inbox-role.spec.ts
fail=0

bad() {
  echo "FAIL: SHELL1.1 $1"
  fail=1
}

need() { # file needle what
  local file="$1" needle="$2" what="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($what)"
    return
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$file lacks '$needle' ($what)"
  fi
}

# ── the inbox reads notifications.list and renders its rows ─────────────────────────────────
need "$STATUS" '"notifications.list"' 'the inbox invokes notifications.list'
need "$STATUS" 'ctx.has_action("notifications.list")' 'the inbox is gated by the manifest'
need "$STATUS" 'async fn read_notifications' 'the inbox reads the caller notifications'
need "$STATUS" 'data-testid="inbox-open"' 'the manifest-gated inbox control'
need "$STATUS" 'data-testid="inbox-panel"' 'the inbox overlay'
need "$STATUS" 'data-testid="inbox-row"' 'each notifications.list row renders'
need "$STATUS" 'data-id=id.clone()' 'a row carries its delivery id'
need "$STATUS" 'data-state=state.clone()' 'a row carries its delivery state'
need "$STATUS" 'data-channel=channel.clone()' 'a row carries its channel'

# ── the role preset is chosen from the tenant's configured roles ────────────────────────────
need "$STATUS" '"positions.list"' 'configured roles are read from positions.list'
need "$STATUS" '"departments.list"' 'configured roles are read from departments.list'
need "$STATUS" 'pub fn RolePresetPicker' 'the role preset picker exists'
need "$STATUS" 'data-testid="role-preset"' 'the role preset picker is addressable'
need "$STATUS" 'data-testid="assumed-role"' 'the assumed role view is shown'
need "$STATUS" 'data-view-role' 'the preset changes the view attribute'
need "$STATUS" 'ctx.assume_role(value)' 'assuming a preset calls the view-only state method'

# ── the preset changes only the view; the manifest stays the authority ──────────────────────
need "$STATE" 'pub const VIEW_ROLE_KEY: &str = "conveyor.view_role"' 'the view preset preference key'
need "$STATE" 'pub view_role: RwSignal<Option<String>>' 'the assumed view is a signal'
need "$STATE" 'pub inbox_open: RwSignal<bool>' 'the inbox overlay state is a signal'
need "$STATE" 'pub fn assume_role(&self, role: String)' 'the view-only assume method'
need "$STATE" 'pub fn role(&self) -> Option<String>' 'the authority role is untouched'
if ! awk '/pub fn assume_role/,/^    }/' "$STATE" | grep -Fq 'local_set(VIEW_ROLE_KEY'; then
  bad "assume_role does not persist the per-viewer preference"
fi
if awk '/pub fn assume_role/,/^    }/' "$STATE" | grep -Fq 'invoke('; then
  bad "assume_role emits an action call"
fi

# ── the shell mounts all three surfaces ─────────────────────────────────────────────────────
need "$APP" 'InboxButton' 'the top bar mounts the inbox control'
need "$APP" 'ShellInbox' 'the shell mounts the inbox overlay'
need "$APP" 'RolePresetPicker' 'the sidebar mounts the role preset picker'

# ── the exercising browser scenario is present ──────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" '@verify=' 'the scenario is tagged'
  need "$SPEC" 'SHELL1.1' 'the scenario tag names SHELL1.1'
  need "$SPEC" 'the inbox renders notifications and the role preset never grants authority' 'the scenario title'
  need "$SPEC" 'messages.send' 'the scenario seeds notifications for the principal'
  need "$SPEC" 'positions.create' 'the scenario configures a role'
  need "$SPEC" 'getByTestId("inbox-open")' 'the scenario opens the inbox'
  need "$SPEC" 'inbox-row' 'the scenario asserts the notifications.list rows render'
  need "$SPEC" 'role-preset' 'the scenario selects a role preset'
  need "$SPEC" 'data-view-role' 'the scenario asserts the view changes'
  need "$SPEC" 'conveyor.view_role' 'the scenario asserts the view preference is a client preference'
  need "$SPEC" 'role: ' 'the scenario asserts the authority role is unchanged'
  need "$SPEC" 'notifications.list' 'the scenario proves the manifest gates the inbox control'
  need "$SPEC" 'toHaveCount(0)' 'the scenario asserts an absent manifest control is not rendered'
fi

# ── the shell renders no static fixture ─────────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$STATUS" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $STATUS"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_shell_inbox_role: FAILED" >&2
  exit 1
fi

echo "ok: SHELL1.1 the shell inbox renders notifications.list rows and the role preset changes only the view while the manifest gates every control"
echo "web_shell_inbox_role: passed"
