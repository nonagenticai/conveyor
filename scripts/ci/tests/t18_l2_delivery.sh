#!/usr/bin/env bash
# t18_l2_delivery.sh — T18 (#3189): the L2 programme delivery view — the selected programme's
# projects grouped by meta.tranche in ascending order with an unrecorded group, the observed
# actuals / planned / undated timeline, the benefit rail, the capability rail and their honest
# empty and absent states, with apps/web/e2e/portfolio.spec.ts asserting all of them.
#
# Scenario L2P1.1 — the L2 programme groups projects by tranche in ascending order with a
#   "Tranche not recorded" group, names each group's member projects and counts, and an empty
#   programme says it has no projects without inventing a bar, percentage or fixture.
# Scenario L2P1.2 — the L2 timeline draws actuals from observed card activity, a dashed planned
#   track only for a project with both plan dates, and "no dated activity" for an undated row.
# Scenario L2P2.1 — the benefit and capability rails render each row from the tenant's existing
#   reads (tranches, benefits, links, transitions, measurements, architecture profile, board,
#   contracts, reviews, stakeholder profiles) with no client-authored percentage.
# Scenario L2P2.2 — empty tranche/benefit sets say "no tranche row published" and "no benefit
#   profile published", and an unavailable architecture profile read is named as not yet live
#   with its owning slice T9, never as a zero or a fixture.
# @verify=L2P3.1 — portfolio.spec.ts asserts the tranche grouping, timeline, benefit rail,
#   capability rail and their empty/absent states, and no existing assertion is weakened.
# @verify=L2P3.2 — the L2 implementation adds no fixture, references no new table or action,
#   and web_no_fixture.sh + build-v2-coverage.py --check are green.
#
# This harness is offline and non-compiling: the behavioural half of each UI scenario is the
# Playwright test carrying the scenario id in apps/web/e2e/portfolio.spec.ts, which web.yml executes.
# Scenario attestation runs this script at the PR head; it checks the source seams, the spec
# assertions and the offline coverage/no-fixture checks.
#
# Usage: bash scripts/ci/tests/t18_l2_delivery.sh [L2P1.1|L2P1.2|L2P2.1|L2P2.2|L2P3.1|L2P3.2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

only="${1:-}"
case "$only" in
  ""|L2P1.1|L2P1.2|L2P2.1|L2P2.2|L2P3.1|L2P3.2) ;;
  *)
    echo "t18_l2_delivery: unknown scenario: $only" >&2
    exit 2
    ;;
esac

V2=apps/web/src/screens/v2.rs
SPEC=apps/web/e2e/portfolio.spec.ts
fail=0

bad() { # id message
  echo "FAIL: $1 $2"
  fail=1
}

ok() { # id message
  echo "ok: $1 $2"
}

need() { # id file needle what
  local id="$1" file="$2" needle="$3" what="$4"
  if [ ! -f "$file" ]; then
    bad "$id" "$file is missing ($what)"
    return 0
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$id" "$file lacks '$needle' ($what)"
    return 0
  fi
  return 0
}

absent() { # id file needle what
  local id="$1" file="$2" needle="$3" what="$4"
  if [ -f "$file" ] && grep -Fq -- "$needle" "$file"; then
    bad "$id" "$file unexpectedly carries '$needle' ($what)"
    return 0
  fi
  return 0
}

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

verify_tag() { printf '@verify=%s' "$1"; }

# ── L2P1.1 — projects grouped by tranche with an unrecorded group ──────────────────────────
if runs L2P1.1; then
  before=$fail
  need L2P1.1 "$V2" 'fn L2ProgrammeView' 'the L2 programme component'
  need L2P1.1 "$V2" 'fn l2_tranche_groups' 'the tranche grouping function'
  need L2P1.1 "$V2" 'fn l2_tranche_number' 'the meta.tranche reader'
  need L2P1.1 "$V2" '"Tranche not recorded"' 'the explicit untranched group label'
  need L2P1.1 "$V2" 'data-testid="l2-tranche-group"' 'the tranche group test id'
  need L2P1.1 "$V2" 'data-testid="l2-tranche-group-label"' 'the group label test id'
  need L2P1.1 "$V2" 'data-testid="l2-tranche-group-count"' 'the group count test id'
  need L2P1.1 "$V2" 'data-tranche=key.clone()' 'the group exposes its tranche key'
  need L2P1.1 "$V2" 'data-testid="l2-no-projects"' 'the empty-programme test id'
  need L2P1.1 "$V2" '"No projects in this programme yet."' 'the honest empty-programme copy'
  need L2P1.1 "$V2" '(Some(a), Some(b)) => a.cmp(&b)' 'numeric tranche groups sort ascending'
  need L2P1.1 "$SPEC" "$(verify_tag L2P1.1)" 'the Playwright scenario tag'
  need L2P1.1 "$SPEC" 'the L2 programme groups its projects by tranche with an unrecorded group' 'the scenario title'
  need L2P1.1 "$SPEC" 'l2-tranche-group' 'the scenario asserts the tranche groups'
  need L2P1.1 "$SPEC" 'Tranche not recorded' 'the scenario asserts the unrecorded group'
  need L2P1.1 "$SPEC" 'No projects in this programme' 'the scenario asserts the empty programme'
  need L2P1.1 "$SPEC" 'l2-no-projects' 'the scenario asserts the empty test id'
  if [ "$fail" -eq "$before" ]; then
    ok L2P1.1 "the L2 programme groups projects by tranche with an unrecorded group and an honest empty state"
  fi
fi

# ── L2P1.2 — the timeline: actuals, planned only with both dates, undated honestly ─────────
if runs L2P1.2; then
  before=$fail
  need L2P1.2 "$V2" 'fn load_l2_activity' 'the observed card activity read'
  need L2P1.2 "$V2" 'card.created_at' 'observed card start timestamps'
  need L2P1.2 "$V2" 'card.list_changed_at' 'observed card lane-change timestamps'
  need L2P1.2 "$V2" 'card.archived_at' 'observed card archive timestamps'
  need L2P1.2 "$V2" 'fn l2_plan_window' 'the both-plan-dates guard'
  need L2P1.2 "$V2" '"plan_start"' 'the plan start meta key'
  need L2P1.2 "$V2" '"plan_end"' 'the plan end meta key'
  need L2P1.2 "$V2" 'fn l2_bar_style' 'the actuals/planned bar geometry'
  need L2P1.2 "$V2" 'fn l2_timeline_track' 'the timeline track renderer'
  need L2P1.2 "$V2" 'data-testid="l2-actual"' 'the actuals bar test id'
  need L2P1.2 "$V2" 'data-testid="l2-plan"' 'the planned track test id'
  need L2P1.2 "$V2" 'data-testid="l2-nodate"' 'the undated row test id'
  need L2P1.2 "$V2" '"no dated activity"' 'the honest undated copy'
  need L2P1.2 "$V2" '"closed" || project.status == "archived"' 'a closed/archived project ends at its close'
  need L2P1.2 "$V2" 'clock.max(at)' 'an in-flight bar runs to the read clock'
  need L2P1.2 "$SPEC" "$(verify_tag L2P1.2)" 'the Playwright scenario tag'
  need L2P1.2 "$SPEC" 'the L2 programme timeline draws actuals, planned tracks only with both dates, and undated rows honestly' 'the scenario title'
  need L2P1.2 "$SPEC" 'l2-actual' 'the scenario asserts the actuals bar'
  need L2P1.2 "$SPEC" 'l2-plan' 'the scenario asserts the planned track'
  need L2P1.2 "$SPEC" 'l2-nodate' 'the scenario asserts the undated row'
  need L2P1.2 "$SPEC" 'no dated activity' 'the scenario asserts the undated copy'
  need L2P1.2 "$SPEC" 'planned 2027-01-04 → 2027-02-12' 'the scenario asserts the recorded plan window'
  if [ "$fail" -eq "$before" ]; then
    ok L2P1.2 "the L2 timeline draws actuals, a planned track only with both dates, and an honest undated row"
  fi
fi

# ── L2P2.1 — the benefit and capability rails from existing reads ──────────────────────────
if runs L2P2.1; then
  before=$fail
  need L2P2.1 "$V2" '"tranches.list"' 'the tranche read'
  need L2P2.1 "$V2" '"tranches.review_list"' 'the tranche review read'
  need L2P2.1 "$V2" '"benefits.list"' 'the benefit profile read'
  need L2P2.1 "$V2" '"benefits.link_list"' 'the benefit-map edge read'
  need L2P2.1 "$V2" '"benefits.transition_list"' 'the benefit transition read'
  need L2P2.1 "$V2" '"benefits.measurement_list"' 'the benefit measurement read'
  need L2P2.1 "$V2" '"architecture.profile_get"' 'the ADM profile read'
  need L2P2.1 "$V2" '"architecture.board_list"' 'the board read'
  need L2P2.1 "$V2" '"architecture.contracts_list"' 'the contract read'
  need L2P2.1 "$V2" '"architecture.reviews_list"' 'the compliance review read'
  need L2P2.1 "$V2" '"stakeholders.profile_list"' 'the stakeholder profile read'
  need L2P2.1 "$V2" 'data-testid="l2-tranche-rail"' 'the tranche rail test id'
  need L2P2.1 "$V2" 'data-testid="l2-benefit-rail"' 'the benefit rail test id'
  need L2P2.1 "$V2" 'data-testid="l2-benefit-row"' 'the benefit row test id'
  need L2P2.1 "$V2" 'data-testid="l2-capability-rail"' 'the capability rail test id'
  need L2P2.1 "$V2" 'data-testid="l2-capability-summary"' 'the capability summary test id'
  need L2P2.1 "$V2" 'data-testid="l2-capability-counts"' 'the capability counts test id'
  need L2P2.1 "$V2" 'fn l2_benefit_rows' 'the benefit rail row builder'
  need L2P2.1 "$V2" '"baseline ' 'the benefit baseline cell'
  need L2P2.1 "$V2" '"Δ ' 'the benefit delta cell'
  need L2P2.1 "$V2" ' · target ' 'the benefit target cell'
  need L2P2.1 "$V2" '"realised"' 'the realised benefit state'
  need L2P2.1 "$V2" '"ADM profile ' 'the capability profile status'
  need L2P2.1 "$V2" '"board ' 'the capability board status'
  need L2P2.1 "$V2" '"contract' 'the capability contract count'
  need L2P2.1 "$V2" 'stakeholder profile' 'the related stakeholder count'
  need L2P2.1 "$V2" 'benefit-map edge' 'the related benefit-map edge count'
  need L2P2.1 "$V2" 'compliance review' 'the related compliance review count'
  need L2P2.1 "$SPEC" "$(verify_tag L2P2.1)" 'the Playwright scenario tag'
  need L2P2.1 "$SPEC" 'the L2 benefit and capability rails render rows from existing reads' 'the scenario title'
  need L2P2.1 "$SPEC" 'l2-benefit-row' 'the scenario asserts the benefit rows'
  need L2P2.1 "$SPEC" 'Δ +4' 'the scenario asserts the computed delta from the reads'
  need L2P2.1 "$SPEC" 'l2-capability-summary' 'the scenario asserts the capability summary'
  need L2P2.1 "$SPEC" 'l2-capability-counts' 'the scenario asserts the related counts'
  need L2P2.1 "$SPEC" 'no client-authored percentage' 'the scenario asserts no percentage'
  if [ "$fail" -eq "$before" ]; then
    ok L2P2.1 "the benefit and capability rails render their rows from existing reads with no authored percentage"
  fi
fi

# ── L2P2.2 — empty and absent rails are named honestly ─────────────────────────────────────
if runs L2P2.2; then
  before=$fail
  need L2P2.2 "$V2" '"no tranche row published"' 'the empty tranche rail copy'
  need L2P2.2 "$V2" '"no benefit profile published"' 'the empty benefit rail copy'
  need L2P2.2 "$V2" 'data-testid="l2-tranche-rail-empty"' 'the empty tranche rail test id'
  need L2P2.2 "$V2" 'data-testid="l2-benefit-rail-empty"' 'the empty benefit rail test id'
  need L2P2.2 "$V2" 'data-testid="l2-capability-absent"' 'the absent capability read test id'
  need L2P2.2 "$V2" 'not yet live' 'the absent capability copy names not-yet-live'
  need L2P2.2 "$V2" 'owner: T9' 'the absent capability copy names owning slice T9'
  need L2P2.2 "$SPEC" "$(verify_tag L2P2.2)" 'the Playwright scenario tag'
  need L2P2.2 "$SPEC" 'the L2 rails name absent reads and empty sets honestly' 'the scenario title'
  need L2P2.2 "$SPEC" 'no tranche row published' 'the scenario asserts the empty tranche copy'
  need L2P2.2 "$SPEC" 'no benefit profile published' 'the scenario asserts the empty benefit copy'
  need L2P2.2 "$SPEC" 'withoutAction(page, "architecture.profile_get")' 'the scenario removes the profile read from the manifest'
  need L2P2.2 "$SPEC" 'l2-capability-absent' 'the scenario asserts the absent capability state'
  need L2P2.2 "$SPEC" 'not yet live' 'the scenario asserts the not-yet-live copy'
  need L2P2.2 "$SPEC" 'T9' 'the scenario asserts the owning slice'
  if [ "$fail" -eq "$before" ]; then
    ok L2P2.2 "the rails name empty sets and absent capability reads honestly with the owning slice"
  fi
fi

# ── L2P3.1 — portfolio.spec.ts asserts the L2 grouping and rails, none weakened ────────────
if runs L2P3.1; then
  before=$fail
  need L2P3.1 "$SPEC" "$(verify_tag L2P1.1)" 'the grouping scenario tag'
  need L2P3.1 "$SPEC" "$(verify_tag L2P1.2)" 'the timeline scenario tag'
  need L2P3.1 "$SPEC" "$(verify_tag L2P2.1)" 'the rails scenario tag'
  need L2P3.1 "$SPEC" "$(verify_tag L2P2.2)" 'the empty/absent scenario tag'
  need L2P3.1 "$SPEC" 'l2-tranche-group' 'the spec asserts the tranche grouping'
  need L2P3.1 "$SPEC" 'l2-project-row' 'the spec asserts the project timeline rows'
  need L2P3.1 "$SPEC" 'l2-tranche-rail' 'the spec asserts the tranche rail'
  need L2P3.1 "$SPEC" 'l2-benefit-rail' 'the spec asserts the benefit rail'
  need L2P3.1 "$SPEC" 'l2-capability-rail' 'the spec asserts the capability rail'
  need L2P3.1 "$SPEC" 'l2-tranche-rail-empty' 'the spec asserts the empty tranche state'
  need L2P3.1 "$SPEC" 'l2-benefit-rail-empty' 'the spec asserts the empty benefit state'
  need L2P3.1 "$SPEC" 'l2-capability-absent' 'the spec asserts the absent capability state'
  # No existing assertion weakened: the pre-existing delivery/portfolio scenarios stay present.
  need L2P3.1 "$SPEC" "the delivery view renders L1-L4 and the work package's execution" 'the existing L1-L4 delivery test'
  need L2P3.1 "$SPEC" 'the portfolio level draws the Gantt region and names undated rows' 'the updated portfolio-level date and Gantt test'
  need L2P3.1 "$SPEC" 'No projects in this tenant yet.' 'the existing empty-tenant assertion'
  need L2P3.1 "$SPEC" 'No projects in this programme yet.' 'the existing empty-programme assertion'
  need L2P3.1 "$SPEC" 'forced by the spec' 'the existing error-panel assertion'
  need L2P3.1 "$SPEC" "another tenant's project is refused by the server" 'the existing tenant-refusal test'
  need L2P3.1 "$SPEC" 'the level selector narrows the delivery view to a programme and a project' 'the existing level-selector test'
  if [ "$fail" -eq "$before" ]; then
    ok L2P3.1 "portfolio.spec.ts asserts the L2 tranche grouping, timeline, benefit and capability rails and their empty/absent states without weakening an existing assertion"
  fi
fi

# ── L2P3.2 — no fixture, no new table/action, coverage record current ──────────────────────
if runs L2P3.2; then
  before=$fail
  nofix_log="$(mktemp)"
  if ! bash scripts/ci/tests/web_no_fixture.sh >"$nofix_log" 2>&1; then
    bad L2P3.2 "web_no_fixture.sh refused: $(tail -1 "$nofix_log")"
  fi
  rm -f "$nofix_log"

  cov_log="$(mktemp)"
  if ! python3 scripts/build-v2-coverage.py --check >"$cov_log" 2>&1; then
    bad L2P3.2 "build-v2-coverage.py --check failed: $(tail -1 "$cov_log")"
  fi
  rm -f "$cov_log"

  if ! python3 - <<'PY'
import json
import pathlib
import re
import sys

text = pathlib.Path("apps/web/src/screens/v2.rs").read_text(encoding="utf-8")
start = text.find("// L2 PROGRAMME DELIVERY")
if start < 0:
    print("the L2 PROGRAMME DELIVERY block marker is missing")
    sys.exit(1)
body = text[start:]
actions = set(
    json.loads(
        pathlib.Path("docs/design/data/actions.json").read_text(encoding="utf-8")
    )["actions"]
)
used = sorted(
    set(
        re.findall(
            r'"((?:tranches|benefits|architecture|stakeholders)\.[a-z_]+)"', body
        )
    )
)
if not used:
    print("the L2 view references no existing action read")
    sys.exit(1)
unknown = [name for name in used if name not in actions]
if unknown:
    print("the L2 view references actions not in the registry dump: " + ", ".join(unknown))
    sys.exit(1)
if re.search(r"\bCREATE\s+TABLE\b", body, re.I):
    print("the L2 view contains table DDL")
    sys.exit(1)
if re.search(r"\b(?:const|static)\s+[A-Z0-9_]*FIXTURE|data-fixture=|include_(?:str|bytes)!", body):
    print("the L2 view binds a fixture")
    sys.exit(1)
PY
  then
    bad L2P3.2 "the L2 view references only existing actions and adds no table or fixture"
  fi
  if [ "$fail" -eq "$before" ]; then
    ok L2P3.2 "web_no_fixture.sh and build-v2-coverage.py --check pass; the L2 view adds no table, action or fixture"
  fi
fi

exit "$fail"
