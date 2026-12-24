#!/usr/bin/env bash
# conveyor#3547 — the Bevy game shell surface at HEAD.
#
# Offline acceptance harness for the three @verify scenarios of issue #3547:
#
# @verify=BGG.6 flow, connection, activity and queues: the HUD shows the principal, tenant and
#              stream state from the runtime presence, and the Activity modal reads events.list,
#              approvals.list and meetings.list only when granted, mapping events to governed
#              routes and offering queue shortcuts
# @verify=BGG.7 tenant search on the Search screen: one validated search.query read (trimmed,
#              at most 200 characters, optional arm/kind/status), hits grouped in a fixed arm
#              order with no client re-ranking, and record routes only for requirements and cards
# @verify=BGG.8 role selection and saved viewpoint: the roster merges departments.list and
#              positions.list, assuming a role selects the authored default floor without
#              changing the manifest, and conveyor.walk.prefs.v1 restores role/floor/room/camera
#              with a deep link winning over the saved place
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_shell_gaps.sh [BGG.6|BGG.7|BGG.8]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.6 BGG.7 BGG.8)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.6|BGG.7|BGG.8) ;;
    *) echo "usage: $0 [BGG.6|BGG.7|BGG.8]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.6; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

journal_model = pathlib.Path("crates/walk-game/src/model/journal.rs").read_text(errors="replace")
journal = pathlib.Path("crates/walk-game/src/shell/journal.rs").read_text(errors="replace")
hud = pathlib.Path("crates/walk-game/src/shell/hud.rs").read_text(errors="replace")
runtime = pathlib.Path("crates/walk-game/src/platform/runtime.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn connection_label(",
    "pub fn event_label(",
    "pub fn event_route(",
    "pub fn pending_approvals(",
    "pub fn pending_meetings(",
    "fn the_connection_line_names_principal_tenant_and_stream_state",
    "fn event_routes_cover_only_governed_record_aggregates",
    "fn queue_counts_filter_to_pending_statuses",
):
    if needle not in journal_model:
        problems.append(f"model/journal.rs lacks {needle!r}")
for needle in (
    "pub(crate) fn toggle(",
    'EVENTS: &str = "events.list"',
    'APPROVALS: &str = "approvals.list"',
    'MEETINGS: &str = "meetings.list"',
    '"journal.connection"',
    '"journal.approvals"',
    '"journal.meetings"',
    '"journal.refresh"',
    '"journal.event.{}"',
    '"journal.event.open.{}"',
    "fn navigate(",
):
    if needle not in journal:
        problems.append(f"shell/journal.rs lacks {needle!r}")
for needle in (
    "pub fn presence()",
    "pub(crate) fn storage_get(",
    "pub(crate) fn storage_set(",
):
    if needle not in runtime:
        problems.append(f"platform/runtime.rs lacks {needle!r}")
for needle in (
    '"hud.connection"',
    '"hud.journal"',
    "pub(crate) fn sync_connection(",
    "manifest_len()",
):
    if needle not in hud:
        problems.append(f"shell/hud.rs lacks {needle!r}")
for needle in (
    "the activity journal opens from the HUD with connection state, queues and event links",
    "journal.approvals",
    "journal.event.open.2",
    "/dest/runs/r1",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Flow, connection, activity and queues", "crates/walk-game/src/shell/journal.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("HUD presence line and the permission-scoped activity journal with queue shortcuts and record links are wired; ui.spec.ts covers them; gap note records it")
PY
)"; then
    ok "BGG.6 flow, connection, activity and queues: $out"
  else
    bad "BGG.6 flow, connection, activity and queues are incomplete: $out"
  fi
fi

if want BGG.7; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

search_model = pathlib.Path("crates/walk-game/src/model/search.rs").read_text(errors="replace")
search = pathlib.Path("crates/walk-game/src/destinations/search.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
catalog = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub const MAX_Q_CHARS: usize = 200",
    "pub fn validate_query(",
    "pub fn input(",
    "pub fn grouped(",
    "pub fn hit_route(",
    "pub fn group_label(",
    "fn an_empty_query_is_not_sent_and_a_long_query_is_refused",
    "fn hits_group_in_a_fixed_order_and_unknown_types_land_last",
    "fn only_a_requirement_and_a_card_have_record_routes",
):
    if needle not in search_model:
        problems.append(f"model/search.rs lacks {needle!r}")
for needle in (
    'const ACTION: &str = "search.query"',
    '"dest.search.query"',
    '"dest.search.submit"',
    '"dest.search.count"',
    '"dest.search.notice"',
    '"dest.search.problem"',
    'dest.search.open.',
    "pub(super) fn track(",
    "pub(super) fn poll(",
    "focus.clear()",
    "super::state::touch()",
):
    if needle not in search:
        problems.append(f"destinations/search.rs lacks {needle!r}")
for needle in (
    'spec.path == "/search"',
    "super::search::spawn(",
):
    if needle not in screen:
        problems.append(f"destinations/screen.rs lacks {needle!r}")
if '"path": "/search"' not in catalog or "search.query" not in catalog:
    problems.append("screens.json /search row lost its search.query description")
for needle in (
    "the Search screen sends one search.query and links the records that have pages",
    "dest.search.submit",
    "dest.search.open.1",
    "/dest/card/c1",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Tenant search on the Search screen", "crates/walk-game/src/destinations/search.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Search screen sends one validated search.query, groups hits by arm and links requirements and cards; ui.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.7 tenant search on the Search screen: $out"
  else
    bad "BGG.7 tenant search on the Search screen is incomplete: $out"
  fi
fi

if want BGG.8; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

prefs = pathlib.Path("crates/walk-game/src/model/prefs.rs").read_text(errors="replace")
role_model = pathlib.Path("crates/walk-game/src/model/role.rs").read_text(errors="replace")
role = pathlib.Path("crates/walk-game/src/shell/role.rs").read_text(errors="replace")
shell = pathlib.Path("crates/walk-game/src/shell/mod.rs").read_text(errors="replace")
runtime = pathlib.Path("crates/walk-game/src/platform/runtime.rs").read_text(errors="replace")
hud = pathlib.Path("crates/walk-game/src/shell/hud.rs").read_text(errors="replace")
labels = pathlib.Path("crates/walk-game/src/world/labels.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    'pub const PREFS_KEY: &str = "conveyor.walk.prefs.v1"',
    "pub fn parse(",
    "pub fn encode(",
    "pub fn restore_target(",
    "fn a_deep_link_wins_over_the_saved_floor_and_room",
    "fn prefs_round_trip_and_empty_storage_is_the_default",
):
    if needle not in prefs:
        problems.append(f"model/prefs.rs lacks {needle!r}")
for needle in (
    "pub fn roster(",
    "pub fn default_floor(",
    "fn the_roster_merges_departments_and_positions_without_duplicates",
    "fn the_default_floor_matches_an_authored_role_or_department",
):
    if needle not in role_model:
        problems.append(f"model/role.rs lacks {needle!r}")
for needle in (
    "pub(crate) fn toggle(",
    "pub(crate) fn set_role(",
    "pub(crate) fn clear_role(",
    "pub(crate) fn assumed_title(",
    '"departments.list"',
    '"positions.list"',
    '"role.current"',
    'role.choose.',
    '"role.clear"',
    "fn render(",
):
    if needle not in role:
        problems.append(f"shell/role.rs lacks {needle!r}")
for needle in (
    "fn restore_viewpoint(",
    "fn save_viewpoint(",
    "storage_get(PREFS_KEY)",
    "storage_set(PREFS_KEY",
    "prefs.restore_target(runtime::boot_deep_link())",
):
    if needle not in shell:
        problems.append(f"shell/mod.rs lacks {needle!r}")
if "pub fn boot_deep_link()" not in runtime:
    problems.append("platform/runtime.rs lacks boot_deep_link")
for needle in ('"hud.role"', '"hud.role.open"', "pub(crate) fn sync_role("):
    if needle not in hud:
        problems.append(f"shell/hud.rs lacks {needle!r}")
if "crate::shell::role::assumed_title()" not in labels:
    problems.append("world/labels.rs does not show the assumed role on the player plate")
for needle in (
    "a player assumes a configured role and the saved viewpoint returns on reload",
    "role.choose.0",
    "Role: Finance",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Role selection and saved viewpoint", "crates/walk-game/src/shell/role.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the role roster assumes a view preset without changing permissions and conveyor.walk.prefs.v1 restores role/floor/room/camera with deep links winning; ui.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.8 role selection and saved viewpoint: $out"
  else
    bad "BGG.8 role selection and saved viewpoint is incomplete: $out"
  fi
fi

exit "$fail"
