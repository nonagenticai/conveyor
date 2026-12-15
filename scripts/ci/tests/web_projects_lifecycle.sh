#!/usr/bin/env bash
# web_projects_lifecycle.sh — the projects index creates, edits and moves a project through
# its lifecycle (conveyor#2726).
#
# PL1.1 — New project (projects.create) and Edit (projects.update) open the schema action sheet
#   gated by the manifest; the new row appears from the refetched server read.
# PL1.2 — a project row offers the lifecycle transitions the server allows (activate, pause,
#   archive, close) and shows the server's refusal verbatim.
# (The scenario tags live on apps/web/e2e/projects.spec.ts; this inventory harness avoids
# repeating the literal tag so each id stays bound to one changed test file.)
#
# Inventory mode proves the screen carries the controls, the manifest gates, the bound record
# sheet and the refetch, and that each scenario is bound to its exercising Playwright spec
# (apps/web/e2e/projects.spec.ts). The live execution of that spec is the required `web-gate`
# run of the full Playwright suite at the PR head (web.yml); no Rust compile or browser starts
# here.
#
# Run: bash scripts/ci/tests/web_projects_lifecycle.sh            # both scenarios
#      bash scripts/ci/tests/web_projects_lifecycle.sh PL1.1     # one scenario
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

PROJECTS=apps/web/src/screens/projects.rs
SPEC=apps/web/e2e/projects.spec.ts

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

scenario_pl1_1() {
  local ok=0
  check_need PL1.1 "$PROJECTS" 'data-testid="project-new"' 'the index renders New project' || ok=1
  check_need PL1.1 "$PROJECTS" 'ctx.has_action("projects.create")' 'New project is manifest-gated' || ok=1
  check_need PL1.1 "$PROJECTS" '"projects.create".to_owned()' 'New project opens projects.create' || ok=1
  check_need PL1.1 "$PROJECTS" 'data-testid="project-edit"' 'each row renders Edit' || ok=1
  check_need PL1.1 "$PROJECTS" 'ctx.has_action("projects.update")' 'Edit is manifest-gated' || ok=1
  check_need PL1.1 "$PROJECTS" 'bound_sheet(' 'Edit binds the row id and version' || ok=1
  check_need PL1.1 "$PROJECTS" '"projects.update"' 'Edit opens projects.update' || ok=1
  check_need PL1.1 "$PROJECTS" 'Some(row_version)' 'Edit sends the row version as If-Match' || ok=1
  check_need PL1.1 "$PROJECTS" '<ActionSheet' 'both actions open the schema action sheet' || ok=1
  check_need PL1.1 "$PROJECTS" 'let _ = refresh.get();' 'the index read depends on the refresh counter' || ok=1
  check_need PL1.1 "$PROJECTS" 'refresh.update(|count| *count += 1)' 'a completed sheet action refetches the index' || ok=1
  check_spec PL1.1 'a new project is created from the index and appears from the server read' || ok=1
  return "$ok"
}

scenario_pl1_2() {
  local ok=0
  check_need PL1.2 "$PROJECTS" 'data-testid="project-activate"' 'a row renders Activate' || ok=1
  check_need PL1.2 "$PROJECTS" 'data-testid="project-pause"' 'a row renders Pause' || ok=1
  check_need PL1.2 "$PROJECTS" 'data-testid="project-archive"' 'a row renders Archive' || ok=1
  check_need PL1.2 "$PROJECTS" 'data-testid="project-close"' 'a row renders Close project' || ok=1
  check_need PL1.2 "$PROJECTS" 'matches!(row_status.as_str(), "draft" | "paused")' 'Activate is offered for draft or paused' || ok=1
  check_need PL1.2 "$PROJECTS" 'row_status.as_str() == "active"' 'Pause is offered for active' || ok=1
  check_need PL1.2 "$PROJECTS" 'row_status.as_str() == "closed"' 'Archive is offered for closed' || ok=1
  check_need PL1.2 "$PROJECTS" 'ctx.has_action("projects.close")' 'Close is manifest-gated' || ok=1
  check_need PL1.2 "$PROJECTS" '"projects.activate"' 'Activate opens projects.activate' || ok=1
  check_need PL1.2 "$PROJECTS" '"projects.pause"' 'Pause opens projects.pause' || ok=1
  check_need PL1.2 "$PROJECTS" '"projects.archive"' 'Archive opens projects.archive' || ok=1
  check_need PL1.2 "$PROJECTS" '"projects.close"' 'Close opens projects.close' || ok=1
  check_spec PL1.2 'a lifecycle transition is recorded and an illegal transition shows the server refusal' || ok=1
  check_spec PL1.2 'getByRole("alert")' 'the spec asserts the server refusal verbatim' || ok=1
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
  "") run PL1.1 scenario_pl1_1; run PL1.2 scenario_pl1_2 ;;
  PL1.1) run PL1.1 scenario_pl1_1 ;;
  PL1.2) run PL1.2 scenario_pl1_2 ;;
  *)
    echo "usage: web_projects_lifecycle.sh [PL1.1|PL1.2]" >&2
    exit 2
    ;;
esac
exit "$fail"
